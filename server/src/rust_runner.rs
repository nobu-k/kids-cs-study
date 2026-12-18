//! Compiling and running single-file Rust programs with `rustc`.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use tokio::process::Command;

use crate::process::{self, Limits, Termination};

/// Settings for [`RustRunner`].
#[derive(Debug, Clone)]
pub struct RustConfig {
    /// The `rustc` executable (a bare name is looked up in `PATH`).
    pub rustc: PathBuf,
    /// Rust edition passed to `rustc --edition`.
    pub edition: String,
    pub compile_limits: Limits,
    pub run_limits: Limits,
}

impl RustConfig {
    /// A configuration with default limits suitable for small teaching programs.
    pub fn new(rustc: impl Into<PathBuf>) -> Self {
        Self {
            rustc: rustc.into(),
            edition: "2024".to_owned(),
            compile_limits: Limits {
                timeout: Duration::from_secs(60),
                max_output_bytes: 256 * 1024,
                max_memory_bytes: None,
                max_file_bytes: None,
            },
            run_limits: Limits {
                timeout: Duration::from_secs(10),
                max_output_bytes: 1024 * 1024,
                max_memory_bytes: Some(1024 * 1024 * 1024),
                max_file_bytes: Some(16 * 1024 * 1024),
            },
        }
    }
}

/// Which step produced a [`RunOutcome`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Compile,
    Run,
}

/// The result of compiling and running a program: the body of `POST /api/run`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunOutcome {
    /// `compile` if compilation failed (nothing was run), otherwise `run`.
    pub phase: Phase,
    /// Exit code of the failed compiler or of the program, if it exited normally.
    pub exit_code: Option<i32>,
    /// The signal that killed the process, if any.
    pub signal: Option<i32>,
    /// Whether the time limit was exceeded.
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    /// Compiler diagnostics: errors, or warnings of a successful build.
    pub compiler_output: String,
    /// Whether some output was cut because it exceeded the limit.
    pub truncated: bool,
    /// Wall-clock time of the last step (compile or run), in milliseconds.
    pub duration_ms: u64,
}

/// Compiles and runs Rust programs.
#[derive(Debug)]
pub struct RustRunner {
    config: RustConfig,
    version: String,
}

impl RustRunner {
    /// Checks that `rustc` can be executed and records its version.
    pub async fn new(config: RustConfig) -> Result<Self> {
        let output = Command::new(&config.rustc)
            .arg("--version")
            .output()
            .await
            .with_context(|| format!("failed to run `{} --version`", config.rustc.display()))?;
        if !output.status.success() {
            bail!(
                "`{} --version` failed: {}",
                config.rustc.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        Ok(Self { config, version })
    }

    /// The output of `rustc --version`, e.g. `rustc 1.99.1 (...)`.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Compiles `code` as `main.rs` and runs the program with `stdin`.
    pub async fn run(&self, code: &str, stdin: &str) -> Result<RunOutcome> {
        let workdir = tempfile::Builder::new()
            .prefix("cs-study-rust-")
            .tempdir()
            .context("failed to create a temporary directory")?;
        tokio::fs::write(workdir.path().join("main.rs"), code)
            .await
            .context("failed to write main.rs")?;
        let binary = workdir.path().join("main");

        let mut rustc = Command::new(&self.config.rustc);
        rustc
            .current_dir(workdir.path())
            .args(["--edition", &self.config.edition])
            .args([
                "--crate-type",
                "bin",
                "--crate-name",
                "main",
                "--color",
                "never",
            ])
            // Optimized, but keep the overflow and debug checks that help when learning.
            .args(["-C", "opt-level=2", "-C", "debug-assertions=on"])
            .args(["-C", "overflow-checks=on"])
            .arg("-o")
            .arg(&binary)
            .arg("main.rs");
        let compiled = process::run(rustc, b"", self.config.compile_limits)
            .await
            .context("failed to start rustc")?;
        let compiler_output = lossy(&compiled.stderr);
        if !compiled.termination.success() {
            return Ok(outcome(
                Phase::Compile,
                &compiled,
                String::new(),
                String::new(),
                compiler_output,
            ));
        }

        let mut program = Command::new(&binary);
        program
            .current_dir(workdir.path())
            .env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .env("HOME", workdir.path())
            .env("LANG", "C.UTF-8");
        let ran = process::run(program, stdin.as_bytes(), self.config.run_limits)
            .await
            .context("failed to start the compiled program")?;
        Ok(outcome(
            Phase::Run,
            &ran,
            lossy(&ran.stdout),
            lossy(&ran.stderr),
            compiler_output,
        ))
    }
}

fn outcome(
    phase: Phase,
    output: &process::Output,
    stdout: String,
    stderr: String,
    compiler_output: String,
) -> RunOutcome {
    let (exit_code, signal, timed_out) = match output.termination {
        Termination::Exited(code) => (Some(code), None, false),
        Termination::Signaled(signal) => (None, Some(signal), false),
        Termination::TimedOut => (None, None, true),
    };
    RunOutcome {
        phase,
        exit_code,
        signal,
        timed_out,
        stdout,
        stderr,
        compiler_output,
        truncated: output.truncated,
        duration_ms: u64::try_from(output.elapsed.as_millis()).unwrap_or(u64::MAX),
    }
}

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
