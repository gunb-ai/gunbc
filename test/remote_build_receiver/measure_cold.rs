// Local measurement of the real client, door and receiver. Run with an empty
// delegated cgroup as described in docs/measurements/remote_build_cold_bundle.
use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn output(command: &mut Command) -> Result<String> {
    let result = command.output()?;
    if !result.status.success() {
        return Err(format!("{command:?}: {}", String::from_utf8_lossy(&result.stderr)).into());
    }
    Ok(String::from_utf8(result.stdout)?.trim().to_owned())
}

fn runtime() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var("COLD_BUNDLE_FIXTURE")?))
}

fn repository() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var("COLD_BUNDLE_REPO")?))
}

fn cgroup() -> Result<PathBuf> {
    let line = fs::read_to_string("/proc/self/cgroup")?;
    let relative = line
        .trim()
        .strip_prefix("0::/")
        .ok_or("requires cgroup v2")?;
    Ok(Path::new("/sys/fs/cgroup").join(relative))
}

fn join_group(group: &Path) -> io::Result<()> {
    fs::write(group.join("cgroup.procs"), std::process::id().to_string())
}

fn read(group: &Path, name: &str) -> io::Result<String> {
    Ok(fs::read_to_string(group.join(name))?.trim().into())
}

fn memory(group: &Path, phase: &str) -> Result<String> {
    let mut values = vec![
        format!("phase={phase}"),
        format!("current={}", read(group, "memory.current")?),
        format!("peak={}", read(group, "memory.peak")?),
    ];
    for line in read(group, "memory.stat")?.lines() {
        if let Some((key @ ("anon" | "file" | "shmem"), value)) = line.split_once(' ') {
            values.push(format!("{key}={value}"));
        }
    }
    Ok(values.join(" "))
}

fn stage(root: &Path, phase: &str, path: &Path) -> Result<()> {
    let mount = output(
        Command::new("findmnt")
            .args(["-n", "-o", "FSTYPE", "-T"])
            .arg(path),
    )?;
    fs::write(
        root.join(format!("{phase}.path")),
        path.as_os_str().as_encoded_bytes(),
    )?;
    fs::write(
        root.join(format!("{phase}.bytes")),
        path.metadata()?.len().to_string(),
    )?;
    fs::write(
        root.join(format!("{phase}.memory")),
        format!("{} mount={mount}", memory(&cgroup()?, phase)?),
    )?;
    Ok(())
}

fn run_entry(repo: &Path, entry: &str, function: &str) -> Command {
    let mut cmd = Command::new(repo.join("target/release/gunbc"));
    cmd.arg("run")
        .arg("--source-root")
        .arg(repo.join("dag"))
        .arg("--source-root")
        .arg(repo.join("src/v2"))
        .arg("--entry")
        .arg(
            repo.join("dag/test/fixture/remote_build_receiver")
                .join(entry),
        )
        .arg("--function")
        .arg(function);
    cmd
}

// The production SSH service opens the client's file as stdin. Substitute a
// pipe for the SSH channel, without loading the payload into this adapter.
fn local_ssh(args: &[String]) -> Result<u8> {
    if !args.starts_with(&["--".into(), "fixture.invalid".into()]) {
        return Err("expected only the local fixture destination".into());
    }
    let root = runtime()?;
    let file = fs::read_link("/proc/self/fd/0")?;
    stage(&root, "sender", &file)?;
    let raw_bytes = fs::metadata(file.with_file_name("source.bundle"))?.len();
    fs::write(root.join("git_bundle.bytes"), raw_bytes.to_string())?;
    let mut child = Command::new(env::current_exe()?)
        .arg("door")
        .env("SSH_ORIGINAL_COMMAND", args[2..].join(" "))
        .stdin(Stdio::piped())
        .spawn()?;
    let mut pipe = child.stdin.take().ok_or("missing receiver pipe")?;
    let copied = io::copy(&mut io::stdin().lock(), &mut pipe);
    drop(pipe);
    let status = child.wait()?;
    fs::write(root.join("streamed.bytes"), copied?.to_string())?;
    Ok(status.code().unwrap_or(1) as u8)
}

fn door() -> Result<u8> {
    let root = runtime()?;
    let repo = repository()?;
    join_group(&cgroup()?.with_file_name("receiver"))?;
    Err(run_entry(&repo, "door.dag", "receive")
        .arg("--arg")
        .arg(format!("command={}", env::var("SSH_ORIGINAL_COMMAND")?))
        .arg("--arg")
        .arg(format!("repo={}", repo.display()))
        .arg("--arg")
        .arg(format!("program={}", root.join("serve-child").display()))
        .arg("--arg")
        .arg(format!("host={}", root.display()))
        .exec()
        .into())
}

fn serving_child(mut args: Vec<String>) -> Result<u8> {
    let root = runtime()?;
    let repo = repository()?;
    let path = args
        .iter()
        .find_map(|s| s.strip_prefix("staged_payload="))
        .ok_or("missing staged argument")?;
    stage(&root, "staged", Path::new(path))?;
    // The existing fixture substitutes only a private instance after principal
    // admission. Keep the production door's arguments and expired pre-seat wall.
    for (flag, value) in [
        (
            "--entry",
            repo.join("dag/test/fixture/remote_build_receiver/serve.dag")
                .display()
                .to_string(),
        ),
        ("--function", "receive".into()),
    ] {
        let arg = args
            .iter()
            .position(|s| s == flag)
            .ok_or("missing handoff argument")?
            + 1;
        *args.get_mut(arg).ok_or("missing handoff value")? = value;
    }
    Err(Command::new(repo.join("target/release/gunbc"))
        .args(args)
        .exec()
        .into())
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    output(Command::new("git").arg("-C").arg(dir).args(args))
}

fn measure(revision: &str, encoding: &str) -> Result<u8> {
    if !matches!(encoding, "raw" | "legacy") {
        return Err("expected raw or legacy".into());
    }
    let repo = env::current_dir()?;
    let group = cgroup()?;
    if read(&group, "cgroup.procs")? != std::process::id().to_string() {
        return Err("measurement requires a cgroup dedicated to this invocation".into());
    }
    let cap: u64 = read(&group, "memory.max")?.parse()?;
    let client = group.join("client");
    let receiver = group.join("receiver");
    fs::create_dir(&client)?;
    fs::create_dir(&receiver)?;
    join_group(&client)?;
    fs::write(group.join("cgroup.subtree_control"), "+memory")?;
    let path = repo
        .join("target")
        .join(format!("cold-bundle-{}", std::process::id()));
    fs::create_dir(&path)?;
    let scratch = Scratch(path);
    let root = &scratch.0;
    let origin = root.join("origin");
    let dest = root.join("source");
    for (key, _) in env::vars().filter(|(key, _)| key.starts_with("GIT_")) {
        env::remove_var(key);
    }
    for (key, value) in [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@localhost"),
        ("GIT_COMMITTER_EMAIL", "fixture@localhost"),
        ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z"),
        ("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z"),
        ("TMPDIR", "/tmp"),
    ] {
        env::set_var(key, value);
    }
    env::set_var("COLD_BUNDLE_REPO", &repo);
    env::set_var("COLD_BUNDLE_FIXTURE", root);
    env::set_var(
        "PATH",
        env::join_paths(std::iter::once(root.clone()).chain(env::split_paths(
            &env::var_os("PATH").ok_or("missing PATH")?,
        )))?,
    );
    let commit = git(
        &repo,
        &["rev-parse", "--verify", &format!("{revision}^{{commit}}")],
    )?;
    let tree = git(&repo, &["rev-parse", &format!("{commit}^{{tree}}")])?;
    for path in [&origin, &dest] {
        output(Command::new("git").args(["init", "--quiet"]).arg(path))?;
    }
    let objects = git(
        &repo,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "objects",
        ],
    )?;
    fs::write(
        origin.join(".git/objects/info/alternates"),
        format!("{objects}\n"),
    )?;
    let snapshot = git(&origin, &["commit-tree", &tree, "-m", "cold fixture"])?;
    git(&origin, &["update-ref", "HEAD", &snapshot])?;
    for name in ["ssh", "serve-child"] {
        symlink(env::current_exe()?, root.join(name))?;
    }
    let status = run_entry(&repo, "cold_client.dag", "send")
        .arg("--arg")
        .arg(format!("repo={}", origin.display()))
        .arg("--arg")
        .arg(format!("snapshot={snapshot}"))
        .arg("--arg")
        .arg(format!("tree={tree}"))
        .arg("--arg")
        .arg(format!("encoding={encoding}"))
        .status()?;
    if !status.success() {
        return Err(format!("cold client exited {status}").into());
    }
    let peaks = [
        memory(&group, "combined-end")?,
        memory(&client, "client-end")?,
        memory(&receiver, "receiver-end")?,
    ];
    let retained = git(
        &dest,
        &[
            "rev-parse",
            &format!("refs/remote-build/snapshots/{snapshot}"),
        ],
    )?;
    if retained != snapshot || git(&dest, &["rev-parse", &format!("{retained}^{{tree}}")])? != tree
    {
        return Err("receiver retained a different snapshot or tree".into());
    }
    let bytes = read(root, "streamed.bytes")?;
    let raw_bytes: u64 = read(root, "git_bundle.bytes")?.parse()?;
    let expected = if encoding == "raw" {
        raw_bytes
    } else {
        raw_bytes.div_ceil(3) * 4
    };
    if raw_bytes == 0 || expected != bytes.parse::<u64>()? {
        return Err("wire bytes disagree with the selected encoding".into());
    }
    for phase in ["sender", "staged"] {
        if read(root, &format!("{phase}.bytes"))? != bytes {
            return Err("payload byte counts disagree".into());
        }
        if Path::new(&read(root, &format!("{phase}.path"))?)
            .parent()
            .ok_or("missing parent")?
            .try_exists()?
        {
            return Err("payload staging directory survived".into());
        }
    }
    println!(
        "source={commit} tree={tree} retained_parentless_commit={retained} encoding={encoding}"
    );
    println!(
        "kernel={} {} seed_sha256={}",
        output(Command::new("uname").arg("-r"))?,
        git(&repo, &["--version"])?,
        output(Command::new("sha256sum").arg(repo.join("target/release/gunbc")))?
            .split_whitespace()
            .next()
            .ok_or("missing digest")?
    );
    println!(
        "git_bundle_bytes={} wire_bytes={bytes} memory_max={cap} swap_max={}",
        read(root, "git_bundle.bytes")?,
        read(&group, "memory.swap.max")?
    );
    println!(
        "memory_events={}",
        read(&group, "memory.events")?.replace('\n', ", ")
    );
    for line in [read(root, "sender.memory")?, read(root, "staged.memory")?]
        .iter()
        .chain(&peaks)
    {
        println!("{line}");
    }
    Ok(0)
}

fn main() -> Result<ExitCode> {
    let args: Vec<_> = env::args().collect();
    let code = match Path::new(&args[0]).file_name().and_then(|n| n.to_str()) {
        Some("ssh") => local_ssh(&args[1..])?,
        Some("serve-child") => serving_child(args[1..].to_vec())?,
        _ => match &args[1..] {
            [mode] if mode == "door" => door()?,
            [revision, encoding] => measure(revision, encoding)?,
            _ => return Err("usage: measure-cold REVISION raw|legacy".into()),
        },
    };
    Ok(ExitCode::from(code))
}
