//! Command line of the page generator, used by //web:pages.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use content_bundler::pages::{Lessons, pages};

/// Writes a page for each topic and each section.
#[derive(Debug, Parser)]
struct Args {
    /// The start page.
    #[arg(long)]
    index: PathBuf,
    /// The content bundle, lessons.json.
    #[arg(long)]
    lessons: PathBuf,
    /// The directory to write to.
    #[arg(long)]
    out: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let read = |path: &PathBuf| {
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))
    };
    let lessons: Lessons =
        serde_json::from_str(&read(&args.lessons)?).context("invalid content bundle")?;
    for (path, text) in pages(&read(&args.index)?, &lessons)? {
        let path = args.out.join(path);
        let directory = path.parent().context("a page is in a directory")?;
        fs::create_dir_all(directory)
            .and_then(|()| fs::write(&path, text))
            .with_context(|| format!("failed to write {}", path.display()))?;
    }
    Ok(())
}
