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

#[cfg(unix)]
#[test]
fn process_staging_reads_a_socket_without_consuming_the_rest_of_the_channel() {
    use std::io::Write;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::{Command, Stdio};

    const CHILD_PATH: &str = "GUNBC_TEST_STDIN_SOCKET_STAGE";
    if let Some(path) = std::env::var_os(CHILD_PATH) {
        assert_eq!(
            file_transport::gunbc_stage_process_stdin(path.to_str().unwrap(), 2).unwrap(),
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
