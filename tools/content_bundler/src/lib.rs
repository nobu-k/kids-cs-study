//! Builds `lessons.json`, the content bundle loaded by the web UI.
//!
//! Bazel's `lessons_bundle` rule (//content:lesson.bzl) writes a spec file
//! that lists, for each lesson, the paths of its metadata (`lesson.toml`), its
//! description (`README.md`), its code per language and an optional stdin
//! file. This crate validates those inputs, renders the Markdown description to
//! HTML and produces a single JSON document.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use pulldown_cmark::{Options, Parser, html};
use serde::{Deserialize, Serialize};

/// Version of the `lessons.json` format (checked by the web UI).
pub const FORMAT_VERSION: u32 = 1;

/// Languages the web UI knows how to present.
pub const KNOWN_LANGUAGES: &[&str] = &["python", "rust"];

/// Input written by the `lessons_bundle` Bazel rule.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub lessons: Vec<LessonSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LessonSpec {
    pub id: String,
    pub meta: PathBuf,
    pub readme: PathBuf,
    pub code: BTreeMap<String, PathBuf>,
    #[serde(default)]
    pub stdin: Option<PathBuf>,
}

/// Contents of `lesson.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonMeta {
    title: String,
    #[serde(default)]
    summary: String,
}

/// The generated `lessons.json`.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    pub version: u32,
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub description_html: String,
    /// Starter code keyed by language id.
    pub code: BTreeMap<String, String>,
    /// Default standard input for the programs.
    pub stdin: String,
}

/// Loads and validates all lessons of `spec`, keeping their order.
pub fn build_bundle(spec: &Spec) -> Result<Bundle> {
    let mut seen = HashSet::new();
    let mut lessons = Vec::with_capacity(spec.lessons.len());
    for lesson in &spec.lessons {
        ensure!(
            seen.insert(lesson.id.as_str()),
            "duplicate lesson id `{}`",
            lesson.id
        );
        lessons.push(load_lesson(lesson).with_context(|| format!("in lesson `{}`", lesson.id))?);
    }
    Ok(Bundle {
        version: FORMAT_VERSION,
        lessons,
    })
}

fn load_lesson(spec: &LessonSpec) -> Result<Lesson> {
    ensure!(
        is_valid_id(&spec.id),
        "invalid lesson id: use lowercase ASCII letters, digits and underscores"
    );
    let meta: LessonMeta = toml::from_str(&read(&spec.meta)?)
        .with_context(|| format!("invalid {}", spec.meta.display()))?;
    ensure!(
        !meta.title.trim().is_empty(),
        "{}: `title` must not be empty",
        spec.meta.display()
    );
    ensure!(
        !spec.code.is_empty(),
        "a lesson needs code for at least one language"
    );
    let mut code = BTreeMap::new();
    for (language, path) in &spec.code {
        ensure!(
            KNOWN_LANGUAGES.contains(&language.as_str()),
            "unknown language `{language}` (known: {})",
            KNOWN_LANGUAGES.join(", ")
        );
        code.insert(language.clone(), read(path)?);
    }
    let stdin = match &spec.stdin {
        Some(path) => read(path)?,
        None => String::new(),
    };
    Ok(Lesson {
        id: spec.id.clone(),
        title: meta.title.trim().to_owned(),
        summary: meta.summary.trim().to_owned(),
        description_html: render_markdown(&read(&spec.readme)?),
        code,
        stdin,
    })
}

/// Renders GitHub-flavoured Markdown (tables, strikethrough, task lists, footnotes) to HTML.
pub fn render_markdown(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(markdown, options));
    out
}

fn is_valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
            }
        }

        fn file(&self, name: &str, contents: &str) -> PathBuf {
            let path = self.dir.path().join(name);
            fs::write(&path, contents).unwrap();
            path
        }

        fn lesson(&self, id: &str, toml: &str, code: &[(&str, &str)]) -> LessonSpec {
            LessonSpec {
                id: id.to_owned(),
                meta: self.file(&format!("{id}.toml"), toml),
                readme: self.file(
                    &format!("{id}.md"),
                    "Some *text*.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
                ),
                code: code
                    .iter()
                    .map(|(language, source)| {
                        let path = self.file(&format!("{id}.{language}"), source);
                        ((*language).to_owned(), path)
                    })
                    .collect(),
                stdin: None,
            }
        }
    }

    #[test]
    fn bundles_lessons_in_order() {
        let fixture = Fixture::new();
        let mut second =
            fixture.lesson("second", "title = \"Second\"", &[("rust", "fn main() {}")]);
        second.stdin = Some(fixture.file("stdin.txt", "42\n"));
        let spec = Spec {
            lessons: vec![
                fixture.lesson(
                    "first",
                    "title = \" First \"\nsummary = \"Hi\"",
                    &[("python", "print(1)"), ("rust", "fn main() {}")],
                ),
                second,
            ],
        };
        let bundle = build_bundle(&spec).unwrap();
        assert_eq!(bundle.version, FORMAT_VERSION);
        let ids: Vec<_> = bundle
            .lessons
            .iter()
            .map(|lesson| lesson.id.as_str())
            .collect();
        assert_eq!(ids, ["first", "second"]);

        let first = &bundle.lessons[0];
        assert_eq!(first.title, "First");
        assert_eq!(first.summary, "Hi");
        assert_eq!(first.code["python"], "print(1)");
        assert!(
            first.description_html.contains("<em>text</em>"),
            "{}",
            first.description_html
        );
        assert!(
            first.description_html.contains("<table>"),
            "{}",
            first.description_html
        );
        assert_eq!(bundle.lessons[1].stdin, "42\n");
    }

    #[test]
    fn serializes_camel_case() {
        let fixture = Fixture::new();
        let spec = Spec {
            lessons: vec![fixture.lesson("a", "title = \"A\"", &[("python", "")])],
        };
        let json = serde_json::to_value(build_bundle(&spec).unwrap()).unwrap();
        assert!(json["lessons"][0]["descriptionHtml"].is_string(), "{json}");
    }

    #[test]
    fn rejects_duplicate_ids() {
        let fixture = Fixture::new();
        let spec = Spec {
            lessons: vec![
                fixture.lesson("a", "title = \"A\"", &[("python", "")]),
                fixture.lesson("a", "title = \"A\"", &[("python", "")]),
            ],
        };
        let error = build_bundle(&spec).unwrap_err();
        assert!(
            format!("{error:#}").contains("duplicate lesson id"),
            "{error:#}"
        );
    }

    #[test]
    fn rejects_unknown_languages() {
        let fixture = Fixture::new();
        let spec = Spec {
            lessons: vec![fixture.lesson("a", "title = \"A\"", &[("cobol", "")])],
        };
        let error = build_bundle(&spec).unwrap_err();
        assert!(
            format!("{error:#}").contains("unknown language"),
            "{error:#}"
        );
    }

    #[test]
    fn rejects_empty_titles_and_unknown_keys() {
        let fixture = Fixture::new();
        for toml in ["title = \" \"", "title = \"A\"\ntitel = \"typo\""] {
            let spec = Spec {
                lessons: vec![fixture.lesson("a", toml, &[("python", "")])],
            };
            assert!(build_bundle(&spec).is_err(), "{toml}");
        }
    }

    #[test]
    fn validates_ids() {
        assert!(is_valid_id("hello_world"));
        assert!(is_valid_id("sort2"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("_hidden"));
        assert!(!is_valid_id("2sort"));
        assert!(!is_valid_id("Hello"));
        assert!(!is_valid_id("a-b"));
    }
}
