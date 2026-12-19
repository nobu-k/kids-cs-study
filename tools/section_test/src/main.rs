//! Test driver for the `section_test` rule (defs.bzl). Configured with
//! environment variables set by the rule:
//!
//! * `SECTION_SOLUTION`: the program with the solution. It must exit with code 0.
//! * `SECTION_EXPECTED_OUTPUT` (optional): file with its exact standard output.
//! * `SECTION_STARTER` (optional): the program students start with. Its tests
//!   must fail, otherwise they do not test what students have to write.
//! * `SECTION_MEASURE` (optional): the program that measures the solution. It must
//!   print measurements for the chart.
//!
//! The Python counterpart is web/testing/run_python_section.mjs.

use std::env;
use std::fs;
use std::process::{Command, ExitCode, Output, Stdio};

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
        let output = run(&starter)?;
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
