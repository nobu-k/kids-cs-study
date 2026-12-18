//! Integration tests for the Rust runner, using rustc from the Bazel toolchain
//! (the same Rust release as the container image).

use std::path::PathBuf;
use std::time::Duration;

use cs_study_server::rust_runner::{Phase, RustConfig, RustRunner};

fn config() -> RustConfig {
    let rustc =
        std::env::var_os("CS_STUDY_TEST_RUSTC").expect("CS_STUDY_TEST_RUSTC is set by Bazel");
    RustConfig::new(std::path::absolute(PathBuf::from(rustc)).unwrap())
}

async fn runner() -> RustRunner {
    RustRunner::new(config()).await.expect("rustc works")
}

#[tokio::test]
async fn reports_the_compiler_version() {
    assert!(runner().await.version().starts_with("rustc 1."));
}

#[tokio::test]
async fn runs_hello_world() {
    let outcome = runner()
        .await
        .run(r#"fn main() { println!("Hello, world!"); }"#, "")
        .await
        .unwrap();
    assert_eq!(outcome.phase, Phase::Run);
    assert_eq!(outcome.exit_code, Some(0), "{outcome:?}");
    assert_eq!(outcome.stdout, "Hello, world!\n");
    assert_eq!(outcome.stderr, "");
    assert!(!outcome.timed_out);
}

#[tokio::test]
async fn feeds_stdin() {
    let code = r#"
use std::io::BufRead;

fn main() {
    let sum: i64 = std::io::stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().trim().parse::<i64>().unwrap())
        .sum();
    println!("{sum}");
}
"#;
    let outcome = runner().await.run(code, "1\n2\n3\n").await.unwrap();
    assert_eq!(outcome.exit_code, Some(0), "{outcome:?}");
    assert_eq!(outcome.stdout, "6\n");
}

#[tokio::test]
async fn reports_compile_errors() {
    let outcome = runner()
        .await
        .run(r#"fn main() { let x: i32 = "text"; }"#, "")
        .await
        .unwrap();
    assert_eq!(outcome.phase, Phase::Compile);
    assert_eq!(outcome.exit_code, Some(1));
    assert!(
        outcome.compiler_output.contains("error[E0308]"),
        "{}",
        outcome.compiler_output
    );
    assert!(
        outcome.compiler_output.contains("main.rs"),
        "{}",
        outcome.compiler_output
    );
    assert_eq!(outcome.stdout, "");
}

#[tokio::test]
async fn keeps_warnings_of_successful_builds() {
    let outcome = runner()
        .await
        .run("fn main() { let unused = 1; }", "")
        .await
        .unwrap();
    assert_eq!(outcome.phase, Phase::Run);
    assert_eq!(outcome.exit_code, Some(0));
    assert!(
        outcome.compiler_output.contains("warning"),
        "{}",
        outcome.compiler_output
    );
}

#[tokio::test]
async fn reports_panics() {
    let code = r#"
fn main() {
    let numbers: Vec<i32> = Vec::new();
    println!("{}", numbers[0]);
}
"#;
    let outcome = runner().await.run(code, "").await.unwrap();
    assert_eq!(outcome.phase, Phase::Run);
    assert_eq!(outcome.exit_code, Some(101));
    assert!(outcome.stderr.contains("panicked"), "{}", outcome.stderr);
}

#[tokio::test]
async fn checks_integer_overflow() {
    let code = r#"
fn main() {
    let x: u8 = std::hint::black_box(255);
    println!("{}", x + 1);
}
"#;
    let outcome = runner().await.run(code, "").await.unwrap();
    assert_eq!(outcome.exit_code, Some(101), "{outcome:?}");
    assert!(outcome.stderr.contains("overflow"), "{}", outcome.stderr);
}

#[tokio::test]
async fn enforces_the_time_limit() {
    let mut config = config();
    config.run_limits.timeout = Duration::from_secs(1);
    let runner = RustRunner::new(config).await.unwrap();
    let outcome = runner
        .run("fn main() { loop { std::hint::spin_loop(); } }", "")
        .await
        .unwrap();
    assert_eq!(outcome.phase, Phase::Run);
    assert!(outcome.timed_out, "{outcome:?}");
    assert_eq!(outcome.exit_code, None);
}
