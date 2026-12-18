//! Test driver for the `program_output_test` rule (defs.bzl).
//!
//! Runs a program and checks that it exits successfully and that its standard
//! output is exactly the expected text (CRLF is treated as LF). Configured with
//! environment variables set by the rule:
//!
//! * `OUTPUT_TEST_PROGRAM`: the program to run;
//! * `OUTPUT_TEST_EXPECTED`: file with the expected standard output;
//! * `OUTPUT_TEST_STDIN` (optional): file fed to the program's standard input.

use std::env;
use std::fs;
use std::io::Write;
use std::process::{Command, ExitCode, Stdio};

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<bool, String> {
    let program = required_env("OUTPUT_TEST_PROGRAM")?;
    let expected = normalize(&read(&required_env("OUTPUT_TEST_EXPECTED")?)?);
    let stdin = match env::var("OUTPUT_TEST_STDIN") {
        Ok(path) if !path.is_empty() => read(&path)?,
        _ => String::new(),
    };

    let mut child = Command::new(&program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("failed to start {program}: {error}"))?;
    let mut child_stdin = child.stdin.take().expect("stdin is piped");
    // Write stdin on another thread so a program that prints a lot before reading
    // cannot deadlock against us.
    let writer = std::thread::spawn(move || {
        let _ = child_stdin.write_all(stdin.as_bytes());
    });
    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to wait for {program}: {error}"))?;
    let _ = writer.join();

    if !output.status.success() {
        eprintln!("FAIL: {program} exited with {}", output.status);
        return Ok(false);
    }
    let actual = normalize(&String::from_utf8_lossy(&output.stdout));
    if actual != expected {
        eprintln!("FAIL: the output of {program} differs from the expected output.");
        eprintln!("{}", describe_difference(&expected, &actual));
        return Ok(false);
    }
    println!("OK: {program} printed the expected output");
    Ok(true)
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("environment variable {name} is not set"))
}

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("failed to read {path}: {error}"))
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Shows both outputs and points at the first line that differs.
fn describe_difference(expected: &str, actual: &str) -> String {
    let first_difference = expected
        .split('\n')
        .zip(actual.split('\n'))
        .position(|(e, a)| e != a)
        .unwrap_or_else(|| expected.split('\n').count().min(actual.split('\n').count()));
    format!(
        "first difference at line {}\n--- expected\n{expected}\n--- actual\n{actual}\n---",
        first_difference + 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_line_endings() {
        assert_eq!(normalize("a\r\nb\n"), "a\nb\n");
    }

    #[test]
    fn finds_the_first_different_line() {
        assert!(describe_difference("a\nb\n", "a\nc\n").starts_with("first difference at line 2"));
        assert!(describe_difference("a\n", "a\nb\n").starts_with("first difference at line 2"));
    }
}
