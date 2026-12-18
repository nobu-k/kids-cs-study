//! Command line: `content_bundler --spec <spec.json> --out <lessons.json>`.
//!
//! Invoked by the `lessons_bundle` rule in //content:lesson.bzl.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use content_bundler::{Spec, build_bundle};

const USAGE: &str = "usage: content_bundler --spec <spec.json> --out <lessons.json>";

fn main() -> Result<()> {
    let mut spec_path = None;
    let mut out_path = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--spec") => spec_path = args.next().map(PathBuf::from),
            Some("--out") => out_path = args.next().map(PathBuf::from),
            _ => bail!("unexpected argument {arg:?}\n{USAGE}"),
        }
    }
    let (Some(spec_path), Some(out_path)) = (spec_path, out_path) else {
        bail!(USAGE);
    };

    let spec_text = fs::read_to_string(&spec_path)
        .with_context(|| format!("failed to read {}", spec_path.display()))?;
    let spec: Spec = serde_json::from_str(&spec_text)
        .with_context(|| format!("invalid spec {}", spec_path.display()))?;
    let bundle = build_bundle(&spec)?;
    let mut json = serde_json::to_string_pretty(&bundle)?;
    json.push('\n');
    fs::write(&out_path, json).with_context(|| format!("failed to write {}", out_path.display()))
}
