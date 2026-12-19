//! Test driver for the `section_test` rule (defs.bzl). Configured with
//! environment variables set by the rule:
//!
//! * `SECTION_SOLUTION`: the program with the solution. It must exit with code 0.
//! * `SECTION_EXPECTED_OUTPUT` (optional): file with its exact standard output.
//! * `SECTION_STARTER` (optional): the program students start with. Its tests
//!   must fail, otherwise they do not test what students have to write. It may also
//!   never finish in `check_finishes` (see //content/harness).
//! * `SECTION_MEASURE` (optional): the program that measures the solution. It must
//!   print measurements for the chart.
//!
//! The Python counterpart is web/testing/run_python_section.mjs.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, ExitCode, Output, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// A program that has not printed anything for this time is too slow.
const PATIENCE: Duration = Duration::from_secs(8);

fn main() -> ExitCode {
    match check() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("FAIL: {message}");
            ExitCode::FAILURE
        }
    }
}

fn check() -> Result<(), String> {
    let solution = env::var("SECTION_SOLUTION").map_err(|_| "SECTION_SOLUTION is not set")?;
    let output = run(&solution)?;
    if !output.status.success() {
        return Err(format!("the solution ended with {}", output.status));
    }
    if let Ok(path) = env::var("SECTION_EXPECTED_OUTPUT") {
        let expected =
            fs::read(&path).map_err(|error| format!("failed to read {path}: {error}"))?;
        if output.stdout != expected {
            return Err(format!(
                "the solution did not print the expected output:\n{}",
                String::from_utf8_lossy(&expected)
            ));
        }
    }

    if let Ok(starter) = env::var("SECTION_STARTER") {
        let Some(output) = run_starter(&starter)? else {
            return Ok(());
        };
        let reports_failure = String::from_utf8_lossy(&output.stdout).contains("FAIL  ");
        if output.status.code() != Some(1) || !reports_failure {
            return Err(format!(
                "the tests must fail with the starter code, but it ended with {}",
                output.status
            ));
        }
    }

    if let Ok(measure) = env::var("SECTION_MEASURE") {
        let output = run(&measure)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let points = stdout.lines().filter(|line| line.starts_with("@point\t"));
        if !output.status.success() || !stdout.contains("@chart\t") || points.count() < 2 {
            return Err(format!(
                "the program must print a chart with measurements; it ended with {}",
                output.status
            ));
        }
    }
    Ok(())
}

/// Runs the program that students start with. Returns `None` if it was stopped
/// because it does not finish for a large input.
fn run_starter(program: &str) -> Result<Option<Output>, String> {
    let fail = |error: std::io::Error| format!("failed to run {program}: {error}");
    let mut child = Command::new(program)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(fail)?;
    let stdout = child.stdout.take().expect("stdout is piped");
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    println!("{program}:");
    let mut lines: Vec<String> = Vec::new();
    loop {
        match receiver.recv_timeout(PATIENCE) {
            Ok(line) => {
                println!("{line}");
                lines.push(line);
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                child.kill().map_err(fail)?;
                child.wait().map_err(fail)?;
                if lines.last().is_some_and(|line| line.starts_with("@try\t")) {
                    println!("(stopped, because it does not finish)");
                    return Ok(None);
                }
                return Err("the starter code hangs outside of check_finishes".to_owned());
            }
        }
    }
    Ok(Some(Output {
        status: child.wait().map_err(fail)?,
        stdout: lines.join("\n").into_bytes(),
        stderr: Vec::new(),
    }))
}

/// Runs a program and shows its output in the test log.
fn run(program: &str) -> Result<Output, String> {
    let output = Command::new(program)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("failed to run {program}: {error}"))?;
    println!("{program}:\n{}", String::from_utf8_lossy(&output.stdout));
    Ok(output)
}
