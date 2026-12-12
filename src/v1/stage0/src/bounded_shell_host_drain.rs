//! Interim v1_interpreter seed host-effect: bounded concurrent shell stream drain.
//!
//! Single authority for enforcement constants and drain semantics until emit-on-demand
//! native serve and the shared `CapturedProcessStream` carrier land. `std.shell_stream_capture`
//! carries scaffold prose and predicate witnesses only — not parallel limits.

// CLIPPY ROSTER -- 2 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::io_other_error,  // 2
)]

use std::io::Read;
use std::process::{Child, ExitStatus};

const FNV1A64_OFFSET: u64 = 0xcbf29ce484222325;
const FNV1A64_PRIME: u64 = 0x100000001b3;

const READ_CHUNK_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamCapturePolicy {
    Discarded,
    /// Stdout default: retain only when the full stream fits; overflow sets `truncated`.
    CompleteWithin {
        max_bytes: usize,
    },
    /// Stderr default: total byte count + digest + bounded tail; truncation explicit.
    DigestAndBoundedTail {
        max_tail_bytes: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamCaptureObservation {
    pub total_bytes: u64,
    pub retained: Vec<u8>,
    pub truncated: bool,
    pub digest_hex: Option<String>,
}

impl StreamCaptureObservation {
    pub fn retained_utf8_lossy_trimmed(&self) -> String {
        String::from_utf8_lossy(&self.retained)
            .trim_end()
            .to_string()
    }

    pub fn retained_bytes(&self) -> usize {
        self.retained.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedStreamEvidence {
    pub total_bytes: u64,
    pub retained_bytes: u64,
    pub truncated: bool,
    pub digest_hex: Option<String>,
    pub retained_text: String,
}

impl CapturedStreamEvidence {
    pub fn from_observation(obs: &StreamCaptureObservation) -> Self {
        Self {
            total_bytes: obs.total_bytes,
            retained_bytes: obs.retained.len() as u64,
            truncated: obs.truncated,
            digest_hex: obs.digest_hex.clone(),
            retained_text: obs.retained_utf8_lossy_trimmed(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellCaptureResult {
    pub exit_status: ExitStatus,
    pub stdout: StreamCaptureObservation,
    pub stderr: StreamCaptureObservation,
}

pub const DEFAULT_SHELL_STDOUT_MAX_BYTES: usize = 8 * 1024 * 1024;
pub const DEFAULT_SHELL_STDERR_TAIL_BYTES: usize = 16 * 1024;

pub fn default_shell_stdout_capture_policy() -> StreamCapturePolicy {
    StreamCapturePolicy::CompleteWithin {
        max_bytes: DEFAULT_SHELL_STDOUT_MAX_BYTES,
    }
}

pub fn default_shell_stderr_capture_policy() -> StreamCapturePolicy {
    StreamCapturePolicy::DigestAndBoundedTail {
        max_tail_bytes: DEFAULT_SHELL_STDERR_TAIL_BYTES,
    }
}

fn fnv1a64_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(FNV1A64_PRIME);
    }
    hash
}

struct RingTail {
    capacity: usize,
    buf: Vec<u8>,
    len: usize,
    start: usize,
}

impl RingTail {
    fn new(capacity: usize) -> Self {
        Self {
            capacity,
            buf: Vec::with_capacity(capacity),
            len: 0,
            start: 0,
        }
    }

    fn push_byte(&mut self, b: u8) {
        if self.capacity == 0 {
            return;
        }
        if self.len < self.capacity {
            if self.buf.len() < self.capacity {
                self.buf.push(b);
            } else {
                self.buf[self.start] = b;
                self.start = (self.start + 1) % self.capacity;
            }
            self.len += 1;
            return;
        }
        self.buf[self.start] = b;
        self.start = (self.start + 1) % self.capacity;
    }

    fn push_slice(&mut self, chunk: &[u8]) {
        for &b in chunk {
            self.push_byte(b);
        }
    }

    fn into_vec(self) -> Vec<u8> {
        if self.len < self.capacity {
            return self.buf;
        }
        let mut out = Vec::with_capacity(self.capacity);
        for i in 0..self.capacity {
            out.push(self.buf[(self.start + i) % self.capacity]);
        }
        out
    }
}

pub fn drain_stream<R: Read>(
    mut reader: R,
    policy: StreamCapturePolicy,
) -> std::io::Result<StreamCaptureObservation> {
    let mut buf = [0u8; READ_CHUNK_BYTES];
    let mut total_bytes: u64 = 0;
    let mut retained = Vec::new();
    let mut ring = match policy {
        StreamCapturePolicy::DigestAndBoundedTail { max_tail_bytes } => {
            Some(RingTail::new(max_tail_bytes))
        }
        _ => None,
    };
    let mut digest = FNV1A64_OFFSET;
    let track_digest = matches!(policy, StreamCapturePolicy::DigestAndBoundedTail { .. });

    let max_complete = match policy {
        StreamCapturePolicy::CompleteWithin { max_bytes } => max_bytes,
        _ => usize::MAX,
    };

    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total_bytes += n as u64;
        let chunk = &buf[..n];
        if track_digest {
            digest = fnv1a64_update(digest, chunk);
        }

        match policy {
            StreamCapturePolicy::Discarded => {}
            StreamCapturePolicy::CompleteWithin { .. } => {
                if total_bytes <= max_complete as u64 {
                    retained.extend_from_slice(chunk);
                }
            }
            StreamCapturePolicy::DigestAndBoundedTail { .. } => {
                if let Some(ring) = ring.as_mut() {
                    ring.push_slice(chunk);
                }
            }
        }
    }

    let retained = match policy {
        StreamCapturePolicy::Discarded => Vec::new(),
        StreamCapturePolicy::CompleteWithin { max_bytes } => {
            if total_bytes > max_bytes as u64 {
                Vec::new()
            } else {
                retained
            }
        }
        StreamCapturePolicy::DigestAndBoundedTail { .. } => ring
            .expect("ring buffer initialized for tail policy")
            .into_vec(),
    };

    let retained_len = retained.len() as u64;
    let truncated = match policy {
        StreamCapturePolicy::CompleteWithin { max_bytes } => total_bytes > max_bytes as u64,
        _ => total_bytes > retained_len,
    };

    Ok(StreamCaptureObservation {
        total_bytes,
        retained,
        truncated,
        digest_hex: if track_digest {
            Some(format!("{:016x}", digest))
        } else {
            None
        },
    })
}

pub fn capture_child_output(
    mut child: Child,
    stdout_policy: StreamCapturePolicy,
    stderr_policy: StreamCapturePolicy,
) -> std::io::Result<ShellCaptureResult> {
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let stdout_handle =
        stdout.map(|out| std::thread::spawn(move || drain_stream(out, stdout_policy)));
    let stderr_handle =
        stderr.map(|err| std::thread::spawn(move || drain_stream(err, stderr_policy)));

    let exit_status = child.wait()?;

    let stdout = match stdout_handle {
        Some(handle) => handle.join().map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::Other, "stdout drain thread panicked")
        })??,
        None => StreamCaptureObservation {
            total_bytes: 0,
            retained: Vec::new(),
            truncated: false,
            digest_hex: None,
        },
    };
    let stderr = match stderr_handle {
        Some(handle) => handle.join().map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::Other, "stderr drain thread panicked")
        })??,
        None => StreamCaptureObservation {
            total_bytes: 0,
            retained: Vec::new(),
            truncated: false,
            digest_hex: None,
        },
    };

    Ok(ShellCaptureResult {
        exit_status,
        stdout,
        stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn complete_within_retains_only_when_fits() {
        let data = vec![b'a'; 64];
        let obs = drain_stream(
            Cursor::new(data.clone()),
            StreamCapturePolicy::CompleteWithin { max_bytes: 128 },
        )
        .expect("drain");
        assert_eq!(obs.total_bytes, 64);
        assert_eq!(obs.retained, data);
        assert!(!obs.truncated);
    }

    #[test]
    fn complete_within_overflow_does_not_retain_prefix() {
        let data = vec![b'a'; 1024];
        let obs = drain_stream(
            Cursor::new(data),
            StreamCapturePolicy::CompleteWithin { max_bytes: 64 },
        )
        .expect("drain");
        assert_eq!(obs.total_bytes, 1024);
        assert!(obs.retained.is_empty());
        assert!(obs.truncated);
    }

    #[test]
    fn tail_policy_retains_suffix_only() {
        let data: Vec<u8> = (0..256).map(|i| (i % 251) as u8).collect();
        let obs = drain_stream(
            Cursor::new(data.clone()),
            StreamCapturePolicy::DigestAndBoundedTail { max_tail_bytes: 16 },
        )
        .expect("drain");
        assert_eq!(obs.total_bytes, 256);
        assert_eq!(obs.retained.len(), 16);
        assert_eq!(&obs.retained, &data[240..]);
        assert!(obs.truncated);
        assert!(obs.digest_hex.is_some());
    }

    #[test]
    fn discarded_counts_without_retaining() {
        let data = vec![0u8; 4096];
        let obs = drain_stream(Cursor::new(data), StreamCapturePolicy::Discarded).expect("drain");
        assert_eq!(obs.total_bytes, 4096);
        assert!(obs.retained.is_empty());
        assert!(obs.truncated);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PER-LEG SHELL WALL-DEADLINE WAIT — ONE AUTHORING OF THE KILL-ON-OVERRUN RULE.
//
// Shared by the interpreter's `v1_interpreter::wait_child_honoring_wall_deadline`
// and the compiled emitted shell lowering (`v1.compiler.emit_rust::emit_shell_call`).
// The guarded MECHANICS are already single-authored and reused verbatim: the
// concurrent bounded drain is `capture_child_output` here, and the group signal
// is `process_group::signal_process_group`. What this function adds is the one
// sequencing of them that implements the rule: a single per-leg clock that
// starts when the caller hands over the child, and whose only trip is a VALUE —
// SIGKILL the child's process group, drain within a bounded grace, report
// `overran = true`. `overran` is true ONLY when that kill actually fired: it is
// never a 0-means-none, never an exit-124 sentinel, and never a fabricated value
// when the kill was refused (that is `KillRefused`, and the caller refuses).
//
// WHY THE OUTER BUDGET IS A CLOSURE AND NOT A PARAMETER. The whole-receipt
// witness budget (`ctx.witness_wall_deadline`) is an OUTER, INDEPENDENT bound
// that only the interpreter enforces; its trip is a refusal, never a per-leg
// overrun. The compiled target has no outer receipt authority to enforce, so it
// passes `None`. Threading it as a caller closure keeps `InterpContext` and its
// typed `InterpError` out of the runtime layer: the caller decides when the
// outer bound has elapsed and how to phrase its own refusal, and this function
// only knows "kill the group and come back."
//
// GROUP-ARMING IS THE CALLER'S, AND CONDITIONAL. When `leg_deadline` is `Some`
// the caller MUST have led the child in its own process group via
// `CommandExt::process_group(0)` — the `POSIX_SPAWN_SETPGROUP` route, NEVER a
// `pre_exec` closure (which forces a `fork()` whose system time the metered
// clock mischarges; `gunbc.recurring_failure_mode::metered_clock_charges_a_cost_the_budget_does_not_intend_to_bound`
// names the instrument). When `leg_deadline` is `None` AND no outer authority is
// supplied, the child stays in the caller's foreground group and this function
// never kills: it drains and returns `Exited`, byte-for-byte the behavior from
// before the per-leg deadline existed, so an interactive Ctrl-C still reaches
// both the caller and its ssh/sshpass children.
// ─────────────────────────────────────────────────────────────────────────────

/// The caller's report on the OUTER bound, consulted once per poll turn.
#[derive(Debug, Clone, Copy)]
pub enum OuterPoll {
    /// Outer budget not elapsed; sleep at most this long before re-checking.
    Wait(std::time::Duration),
    /// Outer budget elapsed: kill the group, then report `LegWait::OuterElapsed`.
    Elapsed,
}

/// Why a wait failed. Distinct shapes so each caller phrases it exactly as
/// before: an io error waiting on the child, and a disconnected drain worker,
/// are two different causes with two different messages.
#[derive(Debug, Clone)]
pub enum WaitFailedCause {
    Io(String),
    Disconnected,
}

/// Outcome of the per-leg wait. The three non-exit variants are deliberately
/// distinct so an overrun (a value), a refused kill (not a value), an outer
/// refusal (not an overrun), and a wait failure (an error) can never be conflated.
pub enum LegWait {
    /// The child exited on its own before any bound tripped.
    Exited { captured: ShellCaptureResult },
    /// The per-leg clock elapsed and the group kill fired. `overran = true`.
    /// `captured` is `None` only when the drain worker did not return within the
    /// post-kill grace (a `setsid` descendant holding a stream open); the
    /// overrun is still a value with empty streams.
    Overrun {
        captured: Option<ShellCaptureResult>,
    },
    /// A group kill was refused: the child is still ours and running, so this is
    /// NOT an overrun. `refusal` is the `UnsignalablePid` display, carried as a
    /// String so a foreign caller can name it; the caller phrases its own refusal.
    KillRefused { refusal: String },
    /// The OUTER bound elapsed and the group was killed. The caller builds its own
    /// typed refusal; this is never `overran = true`.
    OuterElapsed,
    /// The drain worker failed to deliver. A wait failure is an error, never an
    /// overrun.
    WaitFailed(WaitFailedCause),
}

fn kill_leg_group(pid: u32) -> Result<(), String> {
    #[cfg(unix)]
    {
        crate::process_group::signal_process_group(pid, libc::SIGKILL).map_err(|r| r.to_string())
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        Ok(())
    }
}

/// Wait for a shell child, honoring a declared per-leg wall deadline. See the
/// block comment above for the rule, the caller's group-arming obligation, and
/// why the outer budget arrives as a closure.
pub fn wait_child_honoring_leg_deadline(
    mut child: Child,
    stdout_policy: StreamCapturePolicy,
    stderr_policy: StreamCapturePolicy,
    leg_deadline: Option<std::time::Duration>,
    mut outer_poll: Option<&mut dyn FnMut() -> OuterPoll>,
) -> LegWait {
    // No per-leg clock and no outer authority: the pre-deadline behavior exactly —
    // bounded concurrent capture, never an overrun, the child left in the caller's
    // foreground group.
    if leg_deadline.is_none() && outer_poll.is_none() {
        return match capture_child_output(child, stdout_policy, stderr_policy) {
            Ok(captured) => LegWait::Exited { captured },
            Err(e) => LegWait::WaitFailed(WaitFailedCause::Io(e.to_string())),
        };
    }

    let pid = child.id();
    let (tx, rx) = std::sync::mpsc::channel::<std::io::Result<ShellCaptureResult>>();
    // The drain runs on its own thread, concurrently with the wait and with any
    // kill, so a child that fills a pipe buffer cannot wedge the poll loop
    // (srv1 jq stderr wedge, 2026-08-09). `child` is moved here; `pid` was read
    // before the move so the group is still addressable after.
    let worker = std::thread::spawn(move || {
        let result = capture_child_output(child, stdout_policy, stderr_policy);
        let _ = tx.send(result);
    });

    // The per-leg clock starts when the child is ours, independent of the outer budget.
    let leg_start = std::time::Instant::now();

    loop {
        // OUTER bound: a refusal, never a per-leg overrun. Kill the group, then
        // settle the drain under a bounded grace (a `setsid` descendant may hold a
        // stream open, so detach rather than join forever).
        let outer = outer_poll.as_mut().map(|check| check());
        if let Some(OuterPoll::Elapsed) = outer {
            if let Err(refusal) = kill_leg_group(pid) {
                // No signal was sent, so the drain cannot be expected to end: detach
                // and report the refusal rather than wait on a child nobody killed.
                drop(worker);
                return LegWait::KillRefused { refusal };
            }
            if rx.recv_timeout(std::time::Duration::from_secs(2)).is_ok() {
                let _ = worker.join();
            } else {
                drop(worker);
            }
            return LegWait::OuterElapsed;
        }

        // PER-LEG bound: its trip is a VALUE. Kill the group, drain, report overran.
        if let Some(leg) = leg_deadline {
            if leg_start.elapsed() >= leg {
                if let Err(refusal) = kill_leg_group(pid) {
                    // An overrun is a value only when the group was killed.
                    drop(worker);
                    return LegWait::KillRefused { refusal };
                }
                let captured = match rx.recv_timeout(std::time::Duration::from_secs(5)) {
                    Ok(Ok(output)) => {
                        let _ = worker.join();
                        Some(output)
                    }
                    _ => {
                        // Drain did not return within the grace: detach; the overrun
                        // stands with empty streams.
                        drop(worker);
                        None
                    }
                };
                return LegWait::Overrun { captured };
            }
        }

        // Poll so neither bound is overslept: the caller chooses the sleep from its
        // own outer budget; we cap it so the per-leg clock is honored, floored at
        // 1ms so we never busy-spin on a zero remaining.
        let leg_remaining = match leg_deadline {
            Some(d) => {
                let total = d.as_millis() as u64;
                let elapsed = leg_start.elapsed().as_millis() as u64;
                std::time::Duration::from_millis(total.saturating_sub(elapsed))
            }
            None => std::time::Duration::from_millis(u64::MAX),
        };
        let poll = match outer {
            Some(OuterPoll::Wait(sleep)) => sleep
                .min(leg_remaining)
                .min(std::time::Duration::from_millis(250))
                .max(std::time::Duration::from_millis(1)),
            _ => leg_remaining
                .min(std::time::Duration::from_millis(250))
                .max(std::time::Duration::from_millis(1)),
        };

        match rx.recv_timeout(poll) {
            Ok(Ok(captured)) => {
                let _ = worker.join();
                return LegWait::Exited { captured };
            }
            Ok(Err(e)) => {
                let _ = worker.join();
                return LegWait::WaitFailed(WaitFailedCause::Io(e.to_string()));
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                let _ = worker.join();
                return LegWait::WaitFailed(WaitFailedCause::Disconnected);
            }
        }
    }
}
