use std::fs;
use std::io::{self, Cursor, Read};

#[path = "../src/gunbc_file_transport_generated.rs"]
#[allow(dead_code)]
mod file_transport;

#[test]
fn bounded_staging_consumes_at_most_one_lookahead_and_keeps_only_complete_files() {
    let dir = std::env::temp_dir().join(format!("gunbc-bounded-stdin-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("input");
    let path = path.to_str().unwrap();
    let original = [0, 0xff, b'\n'];
    assert_eq!(
        file_transport::gunbc_stage_stdin(path, 3, &original[..]).unwrap(),
        Some(3)
    );
    assert_eq!(fs::read(path).unwrap(), original);
    let mut unread = Cursor::new(&original);
    assert_eq!(
        file_transport::gunbc_stage_stdin(path, 2, &mut unread)
            .unwrap_err()
            .kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(unread.position(), 0);
    fs::remove_file(path).unwrap();
    assert_eq!(
        file_transport::gunbc_stage_stdin(path, 1, &mut unread).unwrap(),
        None
    );
    assert_eq!(unread.position(), 2);
    assert!(!std::path::Path::new(path).exists());

    struct Disconnected;
    impl Read for Disconnected {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }
    let partly_sent = (&original[..]).chain(Disconnected);
    assert_eq!(
        file_transport::gunbc_stage_stdin(path, 8, partly_sent)
            .unwrap_err()
            .kind(),
        io::ErrorKind::ConnectionReset
    );
    assert!(!std::path::Path::new(path).exists());
    assert_eq!(
        file_transport::gunbc_stage_stdin(path, 0, io::empty()).unwrap(),
        Some(0)
    );
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(target_os = "linux")]
fn deadline_in(seconds: i64) -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + seconds
}

#[cfg(target_os = "linux")]
#[test]
fn process_staging_reads_a_socket_without_consuming_the_rest_of_the_channel() {
    use std::io::Write;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::{Command, Stdio};

    const CHILD_PATH: &str = "GUNBC_TEST_STDIN_SOCKET_STAGE";
    if let Some(path) = std::env::var_os(CHILD_PATH) {
        assert_eq!(
            file_transport::gunbc_stage_process_stdin(path.to_str().unwrap(), 2, deadline_in(10))
                .unwrap(),
            None
        );
        return;
    }

    let dir = std::env::temp_dir().join(format!("gunbc-stdin-socket-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("stage");
    let (mut sender, mut receiver) = UnixStream::pair().unwrap();
    sender.write_all(&[0, 0xff, 1, 2]).unwrap();
    sender.shutdown(std::net::Shutdown::Write).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "process_staging_reads_a_socket_without_consuming_the_rest_of_the_channel",
        ])
        .env(CHILD_PATH, &path)
        .stdin(Stdio::from(OwnedFd::from(receiver.try_clone().unwrap())))
        .status()
        .unwrap();
    assert!(status.success());
    let mut remainder = Vec::new();
    receiver.read_to_end(&mut remainder).unwrap();
    assert_eq!(remainder, [2]);
    assert!(!path.exists());
    fs::remove_dir(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn an_unlink_error_preserves_the_observed_byte_limit_refusal() {
    use std::path::Path;

    struct ReplaceStageOnLookahead<'a>(&'a Path);
    impl Read for ReplaceStageOnLookahead<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            fs::rename(self.0, self.0.with_extension("partial"))?;
            fs::create_dir(self.0)?;
            out[0] = 2;
            Ok(1)
        }
    }

    let dir = std::env::temp_dir().join(format!("gunbc-stage-unlink-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let stage = dir.join("request");
    let reader = Cursor::new([1]).chain(ReplaceStageOnLookahead(&stage));
    let result = file_transport::gunbc_stage_stdin(stage.to_str().unwrap(), 1, reader);
    assert_eq!(fs::read(stage.with_extension("partial")).unwrap(), [1]);
    assert!(stage.is_dir());
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(result.unwrap(), None);
}

#[cfg(target_os = "linux")]
#[test]
fn stalled_input_cannot_hold_a_partial_or_exact_length_stage() {
    use std::io::Write;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const MODE: &str = "GUNBC_TEST_STALLED_INPUT";
    if let Some(path) = std::env::var_os(MODE) {
        let error =
            file_transport::gunbc_stage_process_stdin(path.to_str().unwrap(), 2, deadline_in(2))
                .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(!std::path::Path::new(&path).exists());
        return;
    }
    let dir = std::env::temp_dir().join(format!("gunbc-stall-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for bytes in [vec![1], vec![1, 2]] {
        let (mut peer, reader) = UnixStream::pair().unwrap();
        peer.write_all(&bytes).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "stalled_input_cannot_hold_a_partial_or_exact_length_stage",
            ])
            .env(MODE, dir.join("input"))
            .stdin(Stdio::from(OwnedFd::from(reader)))
            .spawn()
            .unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            if Instant::now() > end {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("receiver remained blocked with the peer still connected");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fs::remove_dir(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn abandoned_stages_are_recovered_after_the_last_consumer_exits() {
    use std::io::BufRead;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    const MODE: &str = "GUNBC_TEST_STAGE_OWNER";
    const CHECK: &str = "abandoned_stages_are_recovered_after_the_last_consumer_exits";
    if let Ok(mode) = std::env::var(MODE) {
        if mode == "borrow" || mode == "background" {
            let root = std::env::temp_dir();
            fs::write(root.join(format!("{mode}-ready")), []).unwrap();
            let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while !root.join(format!("stop-{mode}")).exists() && std::time::Instant::now() < end {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            fs::write(root.join(format!("{mode}-done")), []).unwrap();
            return;
        }
        let path = file_transport::gunbc_process_stage("transfer", true).unwrap();
        if mode == "replace" {
            let original = PathBuf::from(&path);
            let tmp = std::env::temp_dir();
            fs::rename(&original, tmp.join("original")).unwrap();
            fs::create_dir(&original).unwrap();
            fs::set_permissions(&original, fs::Permissions::from_mode(0o700)).unwrap();
            fs::write(original.join("unrelated"), "preserve").unwrap();
            fs::write(tmp.join("replacement"), &path).unwrap();
            assert!(file_transport::gunbc_process_stage(&path, false).is_err());
            return;
        }
        if mode == "sweep" {
            file_transport::gunbc_process_stage(&path, false).unwrap();
            return;
        }
        let request = PathBuf::from(&path).join("request");
        fs::write(&request, [0, 255]).unwrap();
        let mut children = Vec::new();
        for role in ["borrow", "background"] {
            let stdin = if role == "borrow" {
                Stdio::from(file_transport::gunbc_open_child_stdin(&request).unwrap())
            } else {
                Stdio::null()
            };
            children.push(
                Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", CHECK])
                    .env(MODE, role)
                    .stdin(stdin)
                    .stdout(Stdio::null())
                    .spawn()
                    .unwrap(),
            );
        }
        // Serial libtest leaves its progress prefix on the current line.
        println!("\nSTAGE={path}");
        for mut child in children {
            child.wait().unwrap();
        }
        return;
    }
    let tmp = std::env::temp_dir().join(format!("gunbc-owner-test-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o700)).unwrap();
    let worker = |mode: &str| {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", CHECK, "--nocapture"])
            .env(MODE, mode)
            .env("TMPDIR", &tmp);
        command
    };
    assert!(worker("replace").status().unwrap().success());
    let replaced = PathBuf::from(fs::read_to_string(tmp.join("replacement")).unwrap());
    let mut owner = worker("hold")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = io::BufReader::new(owner.stdout.take().unwrap());
    let stage = loop {
        let mut line = String::new();
        assert_ne!(output.read_line(&mut line).unwrap(), 0);
        if let Some(path) = line.trim_end().strip_prefix("STAGE=") {
            break PathBuf::from(path);
        }
    };
    let pool = stage.parent().unwrap();
    let foreign = pool.join("stage-99-99");
    fs::create_dir(&foreign).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&foreign, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(foreign.join("belongings"), "untouched").unwrap();
    let symlink = pool.join("stage-98-98");
    std::os::unix::fs::symlink(&foreign, &symlink).unwrap();
    assert!(worker("sweep").status().unwrap().success());
    assert!(stage.join("request").exists());
    // Both children outlive the allocating process. Only one has the staged stdin.
    let wait_file = |name: &str| {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !tmp.join(name).exists() {
            assert!(std::time::Instant::now() < end, "{name} was never observed");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    wait_file("borrow-ready");
    wait_file("background-ready");
    owner.kill().unwrap();
    owner.wait().unwrap();
    assert!(worker("sweep").status().unwrap().success());
    assert!(stage.join("request").exists());
    fs::write(tmp.join("stop-borrow"), []).unwrap();
    wait_file("borrow-done");
    // The borrower may still be exiting after publishing its final signal. Its
    // real stdin lock becomes eligible at close, independently of the other child.
    for _ in 0..100 {
        assert!(worker("sweep").status().unwrap().success());
        if !stage.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!tmp.join("background-done").exists());
    assert!(worker("sweep").status().unwrap().success());
    assert!(!stage.exists());
    assert_eq!(fs::read(foreign.join("belongings")).unwrap(), b"untouched");
    assert!(symlink.is_symlink());
    assert_eq!(fs::read(replaced.join("unrelated")).unwrap(), b"preserve");
    assert!(file_transport::gunbc_process_stage(foreign.to_str().unwrap(), false).is_err());
    fs::write(tmp.join("stop-background"), []).unwrap();
    wait_file("background-done");
    fs::remove_dir_all(tmp).unwrap();
}
