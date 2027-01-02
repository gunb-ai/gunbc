//! Typed Codex app-server --stdio session driver (#8166 RejectAndFinishNow).

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const THREAD_START_TIMEOUT: Duration = Duration::from_secs(30);
const TURN_TERMINAL_TIMEOUT: Duration = Duration::from_secs(600);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
// No production measurement currently establishes how long Codex needs to flush after closing its
// stdin. Five seconds is therefore an explicit policy bound, not a measured fact: exceeding it is
// reported as a refusal below, so evidence can move the bound instead of the overrun staying hidden.
const NATURAL_EXIT_GRACE: Duration = Duration::from_secs(5);
// Likewise, ten seconds is an explicit, unmeasured policy bound for TERM/KILL teardown. Exceeding
// it produces an Unsettled verdict that the session reports as a refusal.
const PROCESS_GROUP_TERMINATION_GRACE: Duration = Duration::from_secs(10);

pub const EXIT_THREAD_START_TIMEOUT: i32 = 97;
pub const EXIT_TURN_TERMINAL_TIMEOUT: i32 = 98;

pub struct CodexStdioSessionRequest<'a> {
    pub executable: &'a Path,
    pub codex_home: &'a Path,
    pub cwd: &'a Path,
    pub preamble_lines: &'a [String],
    pub user_input: &'a str,
    pub client_command_id: &'a str,
    pub client_command_id_path: &'a Path,
    pub thread_start_rpc_id: i64,
    pub turn_start_wire_id: i64,
}

pub struct CodexStdioSessionResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn run_codex_app_server_stdio_session(
    req: CodexStdioSessionRequest<'_>,
) -> Result<CodexStdioSessionResult, String> {
    if !req.executable.is_file() {
        return Err(format!(
            "codex executable missing at {}",
            req.executable.display()
        ));
    }

    std::fs::write(req.client_command_id_path, req.client_command_id)
        .map_err(|e| format!("persist client_command_id: {e}"))?;

    let mut fds = [0i32, 0i32];
    unsafe {
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            return Err(format!("pipe stdin: {}", std::io::Error::last_os_error()));
        }
    }
    use std::os::unix::io::FromRawFd;
    let stdin_rx_file = unsafe { File::from_raw_fd(fds[0]) };
    let stdin_tx_file = unsafe { File::from_raw_fd(fds[1]) };

    let stdout_buf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let stderr_buf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));

    let mut child = spawn_codex_child(&req, stdin_rx_file)?;
    let pid = child.id();

    let stdout_reader = child
        .stdout
        .take()
        .map(|out| spawn_stream_reader(out, Arc::clone(&stdout_buf), "stdout"));
    let stderr_reader = child
        .stderr
        .take()
        .map(|err| spawn_stream_reader(err, Arc::clone(&stderr_buf), "stderr"));

    let stdin_tx_file = stdin_tx_file;
    let preamble: Vec<String> = req.preamble_lines.to_vec();
    let user_input = req.user_input.to_string();
    let thread_start_rpc_id = req.thread_start_rpc_id;
    let turn_start_wire_id = req.turn_start_wire_id;

    let stdout_buf_for_writer = Arc::clone(&stdout_buf);
    let stdin_result = thread::spawn(move || {
        let mut stdin = stdin_tx_file;
        for line in &preamble {
            if writeln!(stdin, "{line}").is_err() {
                return Err("write preamble line failed".to_string());
            }
        }

        let thread_id = poll_thread_start_id(
            &stdout_buf_for_writer,
            thread_start_rpc_id,
            THREAD_START_TIMEOUT,
        )?;

        let turn_line = build_turn_start_line(turn_start_wire_id, &thread_id, &user_input)?;
        if writeln!(stdin, "{turn_line}").is_err() {
            return Err("write turn/start failed".to_string());
        }

        let terminal = poll_turn_terminal(&stdout_buf_for_writer, TURN_TERMINAL_TIMEOUT)?;
        stdin.flush().ok();
        drop(stdin);
        Ok(terminal)
    })
    .join()
    .map_err(|_| "stdin writer panicked".to_string())?;

    // Give Codex its existing clean-EOF exit path, but observe it without reaping: the unreaped
    // leader pins the process-group identity until teardown has finished signalling and observing
    // every descendant. A bounded window also prevents an inherited pipe from blocking teardown.
    let natural_exit = wait_for_natural_exit(pid, NATURAL_EXIT_GRACE);
    let identity = crate::process_group::pin_process_group_identity(pid).map_err(|observed| {
        format!("codex process-group identity was lost before teardown: {observed:?}")
    })?;
    let termination = crate::process_group::terminate_process_group(
        &mut child,
        &identity,
        PROCESS_GROUP_TERMINATION_GRACE,
    );

    if let Some(h) = stdout_reader {
        let _ = h.join();
    }
    if let Some(h) = stderr_reader {
        let _ = h.join();
    }

    let protocol_failure = stdin_result.as_ref().err().map(String::as_str);
    let with_protocol_failure = |message: String| match protocol_failure {
        Some(why) => format!("{message}; session protocol failure: {why}"),
        None => message,
    };
    if let Some(message) = natural_exit_error(natural_exit) {
        return Err(with_protocol_failure(message));
    }
    if !termination.is_settled() {
        return Err(with_protocol_failure(format!(
            "codex process-group teardown did not settle: {termination:?}"
        )));
    }
    let mut exit_code = match termination.settled_leader() {
        Some(crate::process_group::SettledLeader::Exited { code }) => *code,
        Some(crate::process_group::SettledLeader::Signaled { signal }) => 128 + *signal,
        None => {
            return Err(with_protocol_failure(format!(
                "settled codex process-group teardown carried no settled leader: {}",
                termination.state_debug()
            )))
        }
    };

    let stdout = stdout_buf.lock().unwrap().clone();
    let stderr = stderr_buf.lock().unwrap().clone();

    match stdin_result {
        Err(why) if why.starts_with("thread/start") => {
            exit_code = EXIT_THREAD_START_TIMEOUT;
            Ok(CodexStdioSessionResult {
                exit_code,
                stdout,
                stderr: format!("{stderr}\n{why}"),
            })
        }
        Err(why) if why.starts_with("turn terminal") => {
            exit_code = EXIT_TURN_TERMINAL_TIMEOUT;
            Ok(CodexStdioSessionResult {
                exit_code,
                stdout,
                stderr: format!("{stderr}\n{why}"),
            })
        }
        Err(why) => Err(why),
        Ok(terminal_ok) => {
            if !terminal_ok {
                exit_code = EXIT_TURN_TERMINAL_TIMEOUT;
            }
            Ok(CodexStdioSessionResult {
                exit_code,
                stdout,
                stderr,
            })
        }
    }
}

fn natural_exit_error(observation: CodexNaturalExit) -> Option<String> {
    match observation {
        CodexNaturalExit::Exited => None,
        CodexNaturalExit::TimedOut => Some(format!(
            "codex did not exit naturally within {NATURAL_EXIT_GRACE:?}; process group was terminated"
        )),
        CodexNaturalExit::ObservationFailed { detail } => {
            Some(format!("observe codex natural exit: {detail}"))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CodexNaturalExit {
    Exited,
    TimedOut,
    ObservationFailed { detail: String },
}

fn wait_for_natural_exit(pid: u32, budget: Duration) -> CodexNaturalExit {
    let deadline = Instant::now() + budget;
    loop {
        match crate::process_group::observe_leader_without_reaping(pid) {
            crate::process_group::LeaderObservation::ExitedUnreaped => {
                return CodexNaturalExit::Exited
            }
            crate::process_group::LeaderObservation::Running if Instant::now() < deadline => {
                thread::sleep(POLL_INTERVAL);
            }
            crate::process_group::LeaderObservation::Running => return CodexNaturalExit::TimedOut,
            crate::process_group::LeaderObservation::LeaderVanished => {
                return CodexNaturalExit::ObservationFailed {
                    detail: format!("leader {pid} absent before it was reaped"),
                }
            }
            crate::process_group::LeaderObservation::ObservationFailed { detail } => {
                return CodexNaturalExit::ObservationFailed { detail }
            }
        }
    }
}

fn spawn_stream_reader<R: std::io::Read + Send + 'static>(
    reader: R,
    buf: Arc<Mutex<String>>,
    label: &'static str,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut lines = BufReader::new(reader);
        let mut line = String::new();
        loop {
            line.clear();
            match lines.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if let Ok(mut guard) = buf.lock() {
                        guard.push_str(&line);
                    }
                }
                Err(e) => {
                    if let Ok(mut guard) = buf.lock() {
                        guard.push_str(&format!("[drain {label} error: {e}]\n"));
                    }
                    break;
                }
            }
        }
    })
}

fn spawn_codex_child(req: &CodexStdioSessionRequest<'_>, stdin_rx: File) -> Result<Child, String> {
    let mut cmd = std::process::Command::new(req.executable);
    cmd.arg("app-server")
        .arg("--stdio")
        .stdin(Stdio::from(stdin_rx))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("CODEX_HOME", req.codex_home)
        .current_dir(req.cwd);

    // The group mechanics moved to `crate::process_group` when the evaluation-budget falsifier
    // became a second consumer of them; the protocol above and below stays here.
    crate::process_group::spawn_in_new_process_group(&mut cmd)
        .map_err(|e| format!("spawn codex app-server: {e}"))
}

fn poll_thread_start_id(
    stdout_buf: &Arc<Mutex<String>>,
    rpc_id: i64,
    timeout: Duration,
) -> Result<String, String> {
    let deadline = Instant::now() + timeout;
    loop {
        let snapshot = stdout_buf.lock().unwrap().clone();
        for line in snapshot.lines() {
            if let Some(id) = extract_thread_id_for_rpc_response(line, rpc_id) {
                return Ok(id);
            }
        }
        if Instant::now() >= deadline {
            return Err("thread/start: timed out waiting for rpc response".to_string());
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn json_rpc_id_matches(value: &serde_json::Value, expected: i64) -> bool {
    match value {
        serde_json::Value::Number(n) => n.as_i64() == Some(expected),
        serde_json::Value::String(s) => s.parse::<i64>().ok() == Some(expected),
        _ => false,
    }
}

fn extract_thread_id_for_rpc_response(line: &str, rpc_id: i64) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    let id_value = parsed.get("id")?;
    if !json_rpc_id_matches(id_value, rpc_id) {
        return None;
    }
    let result = parsed.get("result")?;
    let thread = result.get("thread")?;
    let id = thread.get("id")?;
    id.as_str().map(|s| s.to_string())
}

fn poll_turn_terminal(stdout_buf: &Arc<Mutex<String>>, timeout: Duration) -> Result<bool, String> {
    let deadline = Instant::now() + timeout;
    loop {
        let snapshot = stdout_buf.lock().unwrap().clone();
        for line in snapshot.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(trimmed) {
                if let Some(method) = parsed.get("method").and_then(|m| m.as_str()) {
                    if method == "turn/completed" || method == "turn/failed" {
                        return Ok(true);
                    }
                }
            }
        }
        if Instant::now() >= deadline {
            return Err(
                "turn terminal: timed out waiting for turn/completed or turn/failed".to_string(),
            );
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn build_turn_start_line(
    turn_start_wire_id: i64,
    thread_id: &str,
    user_input: &str,
) -> Result<String, String> {
    let params = serde_json::json!({
        "threadId": thread_id,
        "input": [{
            "type": "text",
            "text": user_input,
        }],
    });
    let line = serde_json::json!({
        "jsonrpc": "2.0",
        "id": turn_start_wire_id,
        "method": "turn/start",
        "params": params,
    });
    serde_json::to_string(&line).map_err(|e| format!("serialize turn/start: {e}"))
}

fn run_cli(
    mut args: impl Iterator<Item = String>,
) -> Result<CodexStdioSessionResult, (i32, String)> {
    let parse_id = |name: &str, value: Option<String>| {
        let raw = value.ok_or_else(|| (2, format!("missing value for {name}")))?;
        raw.parse::<i64>()
            .map_err(|e| (2, format!("invalid {name} {raw:?}: {e}")))
    };
    let mut executable = None;
    let mut codex_home = None;
    let mut cwd = None;
    let mut preamble_file = None;
    let mut user_input = None;
    let mut client_command_id = None;
    let mut client_command_id_path = None;
    let mut thread_start_id: i64 = 4;
    let mut turn_start_id: i64 = 5;

    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--executable" => executable = args.next(),
            "--codex-home" => codex_home = args.next(),
            "--cwd" => cwd = args.next(),
            "--preamble-file" => preamble_file = args.next(),
            "--user-input" => user_input = args.next(),
            "--client-command-id" => client_command_id = args.next(),
            "--client-command-id-path" => client_command_id_path = args.next(),
            "--thread-start-id" => thread_start_id = parse_id(&flag, args.next())?,
            "--turn-start-id" => turn_start_id = parse_id(&flag, args.next())?,
            _ => {}
        }
    }

    let required =
        |name: &str, value: Option<String>| value.ok_or_else(|| (2, format!("missing {name}")));
    let executable = required("--executable", executable)?;
    let codex_home = required("--codex-home", codex_home)?;
    let cwd = required("--cwd", cwd)?;
    let preamble_file = required("--preamble-file", preamble_file)?;
    let user_input = required("--user-input", user_input)?;
    let client_command_id = required("--client-command-id", client_command_id)?;
    let client_command_id_path = required("--client-command-id-path", client_command_id_path)?;

    let preamble_lines: Vec<String> = std::fs::read_to_string(preamble_file)
        .map_err(|e| (1, format!("read preamble file: {e}")))?
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();

    run_codex_app_server_stdio_session(CodexStdioSessionRequest {
        executable: Path::new(&executable),
        codex_home: Path::new(&codex_home),
        cwd: Path::new(&cwd),
        preamble_lines: &preamble_lines,
        user_input: &user_input,
        client_command_id: &client_command_id,
        client_command_id_path: Path::new(&client_command_id_path),
        thread_start_rpc_id: thread_start_id,
        turn_start_wire_id: turn_start_id,
    })
    .map_err(|why| (1, why))
}

#[allow(clippy::disallowed_macros)]
pub fn run_cli_main() -> i32 {
    match run_cli(std::env::args().skip(1)) {
        Ok(result) => {
            if !result.stdout.is_empty() {
                print!("{}", result.stdout);
            }
            if !result.stderr.is_empty() {
                eprint!("{}", result.stderr);
            }
            result.exit_code
        }
        Err((code, why)) => {
            eprintln!("codex_app_server_stdio_session: {why}");
            code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_checks_ids_immediately_then_required_flags_in_order() {
        let error = |args: &[&str]| run_cli(args.iter().map(|s| s.to_string())).err();
        assert_eq!(
            error(&["--thread-start-id"]),
            Some((2, "missing value for --thread-start-id".to_owned()))
        );
        assert_eq!(
            error(&["--ignore", "--executable", "cmd", "--turn-start-id", "-1"]),
            Some((2, "missing --codex-home".to_owned()))
        );
        assert_eq!(
            error(&["--executable", "cmd", "--executable"]),
            Some((2, "missing --executable".to_owned()))
        );
    }

    #[test]
    fn build_turn_start_line_escapes_json_in_user_input() {
        let line = build_turn_start_line(5, "thread-1", "say \"hi\" and \\ backslash").unwrap();
        assert!(line.contains(r#"\"hi\""#));
        assert!(line.contains(r#"\\"#));
    }

    #[test]
    fn extract_thread_id_for_rpc_response_requires_exact_id_match() {
        let line_id4 = r#"{"jsonrpc":"2.0","id":4,"result":{"thread":{"id":"thread-uuid-1"}}}"#;
        let line_id41 = r#"{"jsonrpc":"2.0","id":41,"result":{"thread":{"id":"wrong-thread"}}}"#;
        assert_eq!(
            extract_thread_id_for_rpc_response(line_id4, 4),
            Some("thread-uuid-1".to_string())
        );
        assert_eq!(extract_thread_id_for_rpc_response(line_id41, 4), None);
    }

    #[test]
    fn substring_id_needle_would_false_positive_on_id_41() {
        let line_id41 = r#"{"jsonrpc":"2.0","id":41,"result":{"thread":{"id":"wrong-thread"}}}"#;
        let false_positive_needle = "\"id\":4";
        assert!(line_id41.contains(false_positive_needle));
        assert_eq!(extract_thread_id_for_rpc_response(line_id41, 4), None);
    }

    #[test]
    fn natural_exit_timeout_is_a_refusal_not_a_silent_termination() {
        let error = natural_exit_error(CodexNaturalExit::TimedOut).expect("timeout must refuse");
        assert!(error.contains("did not exit naturally"));
        assert!(error.contains("process group was terminated"));
    }
}
