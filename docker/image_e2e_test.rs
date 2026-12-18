//! Loads the image into Docker, starts a container and runs the end-to-end
//! checks from //tools/e2e against it. Needs a Docker daemon, so the target is
//! tagged "manual":
//!
//!     bazel test //docker:image_e2e_test

use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};

const IMAGE: &str = "cs-study:latest";
const TOKEN: &str = "e2e-token";

/// Runs a command and returns its trimmed standard output.
fn run(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("failed to run {command:?}"))?;
    if !output.status.success() {
        bail!(
            "{command:?} failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Removes the container when the test ends.
struct Container(String);

impl Drop for Container {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "--force", &self.0])
            .output();
    }
}

#[test]
fn image_end_to_end() -> Result<()> {
    let loader =
        std::env::var("CS_STUDY_IMAGE_LOADER").context("CS_STUDY_IMAGE_LOADER is set by Bazel")?;
    run(&mut Command::new(loader))?;

    let token = format!("CS_STUDY_TOKEN={TOKEN}");
    let container = Container(run(Command::new("docker").args([
        "run",
        "--detach",
        "--publish",
        "127.0.0.1::8080",
        "--env",
        &token,
        IMAGE,
    ]))?);
    let ports = run(Command::new("docker").args(["port", &container.0, "8080/tcp"]))?;
    let address = ports
        .lines()
        .next()
        .context("the container port is not published")?
        .to_owned();

    if let Err(error) = e2e::wait_until_ready(&address, Duration::from_secs(60)) {
        let logs = Command::new("docker")
            .args(["logs", &container.0])
            .output()
            .map(|output| {
                String::from_utf8_lossy(&output.stdout).into_owned()
                    + &String::from_utf8_lossy(&output.stderr)
            })
            .unwrap_or_default();
        bail!("{error:#}\ncontainer logs:\n{logs}");
    }
    e2e::check_site(&address)?;
    e2e::check_local_api(&address, TOKEN)
}
