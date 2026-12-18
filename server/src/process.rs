//! Running programs (the compiler and students' programs) as child processes
//! with resource limits.

use std::io;
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

/// Resource limits for a child process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Wall-clock time limit. The whole process group is killed when it expires.
    pub timeout: Duration,
    /// Maximum number of bytes kept from each of stdout and stderr.
    pub max_output_bytes: usize,
    /// Address-space limit (`RLIMIT_AS`), if any.
    pub max_memory_bytes: Option<u64>,
    /// Largest file the process may write (`RLIMIT_FSIZE`), if any.
    pub max_file_bytes: Option<u64>,
}

/// How a child process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    /// Exited normally with this exit code.
    Exited(i32),
    /// Killed by this signal (e.g. 11 for a segmentation fault).
    Signaled(i32),
    /// Exceeded the time limit and was killed.
    TimedOut,
}

impl Termination {
    /// Whether the process exited with code 0.
    pub fn success(self) -> bool {
        self == Termination::Exited(0)
    }
}

/// The result of [`run`].
#[derive(Debug)]
pub struct Output {
    pub termination: Termination,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// True if stdout or stderr was longer than `max_output_bytes` and got cut.
    pub truncated: bool,
    pub elapsed: Duration,
}

/// Runs `command` to completion, feeding it `stdin` and enforcing `limits`.
///
/// The child runs in its own process group so that it and anything it spawns
/// can be killed together.
pub async fn run(mut command: Command, stdin: &[u8], limits: Limits) -> io::Result<Output> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    apply_unix_limits(&mut command, limits);

    let started = Instant::now();
    let mut child = command.spawn()?;
    let pid = child.id();

    let mut child_stdin = child.stdin.take().expect("stdin is piped");
    let input = stdin.to_vec();
    let writer = tokio::spawn(async move {
        // The program may exit without reading all of its input; ignore broken pipes.
        let _ = child_stdin.write_all(&input).await;
        let _ = child_stdin.shutdown().await;
    });
    let stdout = tokio::spawn(read_capped(
        child.stdout.take().expect("stdout is piped"),
        limits.max_output_bytes,
    ));
    let stderr = tokio::spawn(read_capped(
        child.stderr.take().expect("stderr is piped"),
        limits.max_output_bytes,
    ));

    let termination = match tokio::time::timeout(limits.timeout, child.wait()).await {
        Ok(status) => termination_of(status?),
        Err(_) => {
            kill_process_group(pid);
            let _ = child.kill().await;
            Termination::TimedOut
        }
    };
    let elapsed = started.elapsed();
    // Background processes left behind by the program would keep the pipes open.
    kill_process_group(pid);

    let (stdout, stdout_truncated) = stdout.await.unwrap_or_default();
    let (stderr, stderr_truncated) = stderr.await.unwrap_or_default();
    writer.abort();
    Ok(Output {
        termination,
        stdout,
        stderr,
        truncated: stdout_truncated || stderr_truncated,
        elapsed,
    })
}

/// Reads `reader` to the end, keeping at most `cap` bytes.
async fn read_capped<R: AsyncRead + Unpin>(mut reader: R, cap: usize) -> (Vec<u8>, bool) {
    let mut kept = Vec::new();
    let mut truncated = false;
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let room = cap.saturating_sub(kept.len());
                if n > room {
                    truncated = true;
                }
                kept.extend_from_slice(&buffer[..n.min(room)]);
            }
        }
    }
    (kept, truncated)
}

fn termination_of(status: ExitStatus) -> Termination {
    if let Some(code) = status.code() {
        return Termination::Exited(code);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return Termination::Signaled(signal);
        }
    }
    Termination::Exited(-1)
}

#[cfg(unix)]
fn apply_unix_limits(command: &mut Command, limits: Limits) {
    command.process_group(0);
    let cpu_seconds = limits.timeout.as_secs() + 1;
    // SAFETY: the closure runs in the child between fork and exec. It only calls
    // setrlimit(2), which is async-signal-safe, and does not allocate.
    unsafe {
        command.pre_exec(move || {
            set_limit(libc::RLIMIT_CORE, 0)?;
            set_limit(libc::RLIMIT_CPU, cpu_seconds)?;
            if let Some(bytes) = limits.max_memory_bytes {
                set_limit(libc::RLIMIT_AS, bytes)?;
            }
            if let Some(bytes) = limits.max_file_bytes {
                set_limit(libc::RLIMIT_FSIZE, bytes)?;
            }
            Ok(())
        });
    }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
type Resource = libc::__rlimit_resource_t;
#[cfg(all(unix, not(all(target_os = "linux", target_env = "gnu"))))]
type Resource = libc::c_int;

#[cfg(unix)]
fn set_limit(resource: Resource, value: u64) -> io::Result<()> {
    let limit = libc::rlimit {
        rlim_cur: value as libc::rlim_t,
        rlim_max: value as libc::rlim_t,
    };
    // SAFETY: `limit` is a valid rlimit struct that outlives the call.
    if unsafe { libc::setrlimit(resource, &limit) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn kill_process_group(pid: Option<u32>) {
    #[cfg(unix)]
    if let Some(pid) = pid.and_then(|pid| libc::pid_t::try_from(pid).ok()) {
        // SAFETY: kill(2) has no memory-safety requirements. The process group id
        // equals the child's pid because it was started with process_group(0).
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn limits() -> Limits {
        Limits {
            timeout: Duration::from_secs(10),
            max_output_bytes: 1024,
            max_memory_bytes: None,
            max_file_bytes: None,
        }
    }

    fn sh(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(script);
        command
    }

    #[tokio::test]
    async fn captures_output_and_exit_code() {
        let out = run(sh("echo out; echo err >&2; exit 3"), b"", limits())
            .await
            .unwrap();
        assert_eq!(out.termination, Termination::Exited(3));
        assert_eq!(out.stdout, b"out\n");
        assert_eq!(out.stderr, b"err\n");
        assert!(!out.truncated);
    }

    #[tokio::test]
    async fn feeds_stdin() {
        let out = run(sh("cat"), b"hello", limits()).await.unwrap();
        assert!(out.termination.success());
        assert_eq!(out.stdout, b"hello");
    }

    #[tokio::test]
    async fn kills_the_process_group_on_timeout() {
        let limits = Limits {
            timeout: Duration::from_millis(300),
            ..limits()
        };
        // The background sleep keeps stdout open; it must be killed too.
        let out = run(sh("sleep 30 & sleep 30"), b"", limits).await.unwrap();
        assert_eq!(out.termination, Termination::TimedOut);
        assert!(out.elapsed < Duration::from_secs(5), "{:?}", out.elapsed);
    }

    #[tokio::test]
    async fn truncates_long_output() {
        let out = run(sh("yes | head -c 100000"), b"", limits())
            .await
            .unwrap();
        assert!(out.termination.success());
        assert_eq!(out.stdout.len(), 1024);
        assert!(out.truncated);
    }

    #[tokio::test]
    async fn reports_signals() {
        let out = run(sh("kill -SEGV $$"), b"", limits()).await.unwrap();
        assert_eq!(out.termination, Termination::Signaled(libc::SIGSEGV));
    }
}
