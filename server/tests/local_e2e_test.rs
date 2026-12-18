//! Starts the real server binary with the real web site and the Bazel Rust
//! toolchain, then runs the end-to-end checks from //tools/e2e against it.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail};

const TOKEN: &str = "e2e-token";

struct Server {
    child: Child,
    address: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is set by Bazel"))
}

/// Starts the server on a free port and waits for its "listening on" line.
fn start(extra_args: &[&str]) -> Result<Server> {
    let mut child = Command::new(env("CS_STUDY_SERVER"))
        .args(["--listen", "127.0.0.1:0", "--site", &env("CS_STUDY_SITE")])
        .args(extra_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("failed to start the server")?;
    let stdout = child.stdout.take().expect("stdout is piped");
    let mut lines = BufReader::new(stdout).lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    let Some(address) = first.strip_prefix("listening on ") else {
        let _ = child.kill();
        bail!("unexpected first line from the server: {first:?}");
    };
    let address = address.to_owned();
    // Keep draining stdout so the server never blocks on a full pipe.
    std::thread::spawn(move || lines.for_each(drop));
    Ok(Server { child, address })
}

#[test]
fn local_version() -> Result<()> {
    let server = start(&["--token", TOKEN, "--rustc", &env("CS_STUDY_TEST_RUSTC")])?;
    e2e::check_site(&server.address)?;
    e2e::check_local_api(&server.address, TOKEN)
}

#[test]
fn web_version_preview() -> Result<()> {
    let server = start(&["--static-only"])?;
    e2e::check_site(&server.address)?;
    e2e::check_no_api(&server.address)
}
