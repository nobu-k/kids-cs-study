//! Command line of the content bundler, used by the rules in //content:topic.bzl.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use content_bundler::language::Language;
use content_bundler::topic::{Topic, Variant};
use content_bundler::{Spec, build_bundle};

/// Builds the course content.
#[derive(Debug, Parser)]
struct Args {
    /// JSON file with the topics and their sections.
    #[arg(long)]
    spec: PathBuf,
    /// The file to write.
    #[arg(long)]
    out: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Writes lessons.json, the content bundle for the web UI.
    Bundle,
    /// Writes the program of one section of the spec's only topic.
    Program {
        #[arg(long)]
        section: String,
        /// Language id, e.g. "rust".
        #[arg(long)]
        language: String,
        #[arg(long)]
        variant: ProgramVariant,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ProgramVariant {
    /// The code students start with.
    Starter,
    Solution,
    /// The solution with the measurements instead of the tests.
    Measure,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let spec_text = fs::read_to_string(&args.spec)
        .with_context(|| format!("failed to read {}", args.spec.display()))?;
    let spec: Spec = serde_json::from_str(&spec_text)
        .with_context(|| format!("invalid spec {}", args.spec.display()))?;
    let output = match args.command {
        Command::Bundle => serde_json::to_string_pretty(&build_bundle(&spec)?)? + "\n",
        Command::Program {
            section,
            language,
            variant,
        } => {
            let variant = match variant {
                ProgramVariant::Starter => Variant::Starter,
                ProgramVariant::Solution => Variant::Solution,
                ProgramVariant::Measure => Variant::Measure,
            };
            program(&spec, &section, &language, variant)?
        }
    };
    fs::write(&args.out, output).with_context(|| format!("failed to write {}", args.out.display()))
}

fn program(spec: &Spec, section: &str, language: &str, variant: Variant) -> Result<String> {
    let topic = Topic::load(spec.topics.first().context("the spec has no topic")?)?;
    let language =
        Language::by_id(language).with_context(|| format!("unknown language `{language}`"))?;
    let index = topic
        .position(section)
        .with_context(|| format!("unknown section `{section}`"))?;
    let segments = topic.program(index, language, variant, &spec.read_harness(language)?)?;
    Ok(segments
        .iter()
        .map(|segment| segment.code.as_str())
        .collect())
}
