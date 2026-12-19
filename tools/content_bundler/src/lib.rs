//! Builds the course content from its sources.
//!
//! * [`build_bundle`] creates `lessons.json`, which the web UI loads.
//! * [`pages::pages`] creates the page of each section from `lessons.json`.
//! * [`topic::Topic::program`] assembles the program of one section, which is what
//!   the UI runs. Bazel uses it to test each section's starter code and solution.
//!
//! The Bazel rules in //content:topic.bzl list the topics, and the order of their
//! sections, in a spec file. Module [`topic`] describes the files of a topic.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use pulldown_cmark::{Options, Parser, html};
use serde::{Deserialize, Serialize};

use crate::language::{LANGUAGES, Language};
use crate::topic::{Harness, Question, Segment, Topic, Variant, split_description};

pub mod annotated;
pub mod language;
pub mod pages;
pub mod topic;

/// Version of the `lessons.json` format (checked by the web UI).
pub const FORMAT_VERSION: u32 = 5;

/// Input written by the Bazel rules.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// For each language id, the file with the code that runs a section's tests.
    pub harness: BTreeMap<String, PathBuf>,
    /// For each language id, the file with the code that runs measurements.
    pub measure_harness: BTreeMap<String, PathBuf>,
    pub topics: Vec<TopicSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopicSpec {
    pub id: String,
    /// The topic's source directory.
    pub dir: PathBuf,
    /// The section ids, which are also their directory names, in order.
    pub sections: Vec<String>,
}

impl Spec {
    /// Reads the code that ends the programs in `language`.
    pub fn read_harness(&self, language: &Language) -> Result<Harness> {
        let read_one = |files: &BTreeMap<String, PathBuf>| {
            if !language.has_harness {
                return Ok(String::new());
            }
            let path = files
                .get(language.id)
                .with_context(|| format!("the spec has no {} harness", language.id))?;
            read(path)
        };
        Ok(Harness {
            tests: read_one(&self.harness)?,
            measure: read_one(&self.measure_harness)?,
        })
    }
}

/// The generated `lessons.json`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    pub version: u32,
    pub topics: Vec<BundledTopic>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundledTopic {
    pub id: String,
    pub title: String,
    pub summary: String,
    /// The part of the course. The UI groups the topics by it.
    pub part: String,
    /// The ids of the earlier topics that this one builds on.
    pub after: Vec<String>,
    pub sections: Vec<BundledSection>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundledSection {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub description_html: String,
    /// The starter program for each language id.
    pub code: BTreeMap<&'static str, Vec<Segment>>,
    /// Hints that students can reveal one after the other.
    pub hints_html: Vec<String>,
    /// For each language id, what students could write in the exercise segment.
    pub answer: BTreeMap<&'static str, String>,
    /// For each language id, the code that replaces the tests in order to measure
    /// the program. Empty if there is nothing to measure.
    pub measure: BTreeMap<&'static str, String>,
    /// The id of an animation in //web:src/animation/catalog.ts.
    pub animation: Option<String>,
    /// Questions for students who have solved the section some days ago.
    pub questions: Vec<BundledQuestion>,
    /// Earlier ids of the section. Their addresses lead to it, too.
    pub formerly: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundledQuestion {
    pub question_html: String,
    /// The first one is right.
    pub choices_html: Vec<String>,
    pub explanation_html: String,
}

/// Loads and validates all topics of `spec`, keeping their order.
pub fn build_bundle(spec: &Spec) -> Result<Bundle> {
    let mut seen = HashSet::new();
    let mut topics = Vec::with_capacity(spec.topics.len());
    for topic_spec in &spec.topics {
        ensure!(
            seen.insert(topic_spec.id.as_str()),
            "duplicate topic `{}`",
            topic_spec.id
        );
        let topic = Topic::load(topic_spec)?;
        for earlier in &topic.meta.after {
            ensure!(
                earlier != &topic.id && seen.contains(earlier.as_str()),
                "topic `{}` builds on `{earlier}`, which must come before it",
                topic.id
            );
        }
        topics.push(bundle_topic(spec, &topic)?);
    }
    Ok(Bundle {
        version: FORMAT_VERSION,
        topics,
    })
}

fn bundle_topic(spec: &Spec, topic: &Topic) -> Result<BundledTopic> {
    let mut sections = Vec::with_capacity(topic.sections.len());
    for (index, section) in topic.sections.iter().enumerate() {
        let mut code = BTreeMap::new();
        let mut answer = BTreeMap::new();
        let mut measure = BTreeMap::new();
        for language in LANGUAGES {
            if topic.has_language(language) {
                let harness = spec.read_harness(language)?;
                let program = topic.program(index, language, Variant::Starter, &harness)?;
                code.insert(language.id, program);
                answer.extend(
                    topic
                        .answer(index, language)
                        .map(|text| (language.id, text)),
                );
                let measurements = topic.measurements(index, language, &harness);
                measure.extend(measurements.map(|text| (language.id, text)));
            }
        }
        sections.push(BundledSection {
            id: section.id.clone(),
            title: section.meta.title.trim().to_owned(),
            summary: section.meta.summary.trim().to_owned(),
            description_html: render_description(&section.readme),
            code,
            hints_html: section
                .meta
                .hints
                .iter()
                .map(|hint| render_markdown(hint))
                .collect(),
            answer,
            measure,
            animation: section.meta.animation.clone(),
            questions: section.meta.questions.iter().map(bundle_question).collect(),
            formerly: section.meta.formerly.clone(),
        });
    }
    Ok(BundledTopic {
        id: topic.id.clone(),
        title: topic.meta.title.trim().to_owned(),
        summary: topic.meta.summary.trim().to_owned(),
        part: topic.meta.part.trim().to_owned(),
        after: topic.meta.after.clone(),
        sections,
    })
}

fn bundle_question(question: &Question) -> BundledQuestion {
    BundledQuestion {
        question_html: render_markdown(&question.question),
        choices_html: question
            .choices
            .iter()
            .map(|choice| render_markdown(choice))
            .collect(),
        explanation_html: render_markdown(&question.explanation),
    }
}

/// Renders a description. The parts behind the task are folded.
fn render_description(readme: &str) -> String {
    let (visible, more) = split_description(readme);
    let mut html = render_markdown(visible);
    if !more.is_empty() {
        let titles: Vec<&str> = (more.lines())
            .filter_map(|line| line.strip_prefix("### "))
            .collect();
        html.push_str(&format!(
            "<details class=\"more\"><summary>Good to know: {}</summary>\n{}</details>\n",
            titles.join(" · "),
            render_markdown(more)
        ));
    }
    html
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

pub(crate) fn is_valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub(crate) fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))
}

/// Like [`read`], but returns `None` if the file does not exist.
pub(crate) fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("failed to read {}", path.display())),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// A temporary directory with topic sources.
    pub struct Fixture {
        dir: tempfile::TempDir,
    }

    impl Fixture {
        /// A topic `vector` with the Python sections `push`, `pop` and `grow`.
        pub fn vector() -> Self {
            let fixture = Self {
                dir: tempfile::tempdir().unwrap(),
            };
            fixture.file("harness.py", "run()\n");
            fixture.file("measure.py", "measure()\n");
            fixture.file(
                "vector/topic.toml",
                "title = \" Vector \"\nsummary = \"Arrays\"\npart = \"Data structures\"",
            );
            fixture.file(
                "vector/base.py",
                "#: show\nclass V:\n    #: baseline Constructor\n    def __init__(self): ...\n\n    #: sections\n",
            );
            fixture.file("vector/helpers.py", "helpers\n");
            for (id, needs) in [("push", "grow"), ("pop", "push"), ("grow", "push")] {
                fixture.file(
                    &format!("vector/{id}/section.toml"),
                    &format!(
                        "title = \"{id}\"\nsummary = \"\"\nneeds = [\"{needs}\"]\nhints = [\"Try it.\"]"
                    ),
                );
                fixture.file(&format!("vector/{id}/README.md"), "Some *text*.\n");
                fixture.file(
                    &format!("vector/{id}/code.py"),
                    &format!("def {id}(self):\n    #: begin\n    do_{id}()\n    #: end\n"),
                );
                fixture.file(&format!("vector/{id}/tests.py"), &format!("test {id}\n"));
            }
            // Without needs, `grow` can be used on its own.
            fixture.file(
                "vector/grow/section.toml",
                "title = \"grow\"\nsummary = \"\"\nhints = [\"Try it.\"]",
            );
            fixture
        }

        pub fn file(&self, name: &str, contents: &str) {
            let path = self.dir.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, contents).unwrap();
        }

        pub fn topic(&self, sections: &[&str]) -> TopicSpec {
            TopicSpec {
                id: "vector".to_owned(),
                dir: self.dir.path().join("vector"),
                sections: sections.iter().map(|&id| id.to_owned()).collect(),
            }
        }

        pub fn spec(&self, topics: Vec<TopicSpec>) -> Spec {
            let python = |name| BTreeMap::from([("python".to_owned(), self.dir.path().join(name))]);
            Spec {
                harness: python("harness.py"),
                measure_harness: python("measure.py"),
                topics,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::Fixture;
    use super::*;

    #[test]
    fn bundles_sections_in_order() {
        let fixture = Fixture::vector();
        let spec = fixture.spec(vec![fixture.topic(&["push", "pop", "grow"])]);
        let json = serde_json::to_value(build_bundle(&spec).unwrap()).unwrap();
        assert_eq!(json["version"], FORMAT_VERSION);
        let topic = &json["topics"][0];
        assert_eq!(topic["title"], "Vector");
        let ids: Vec<_> = topic["sections"]
            .as_array()
            .unwrap()
            .iter()
            .map(|section| section["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["push", "pop", "grow"]);

        let push = &topic["sections"][0];
        assert_eq!(push["descriptionHtml"], "<p>Some <em>text</em>.</p>\n");
        let segments = push["code"]["python"].as_array().unwrap();
        let exercise = segments
            .iter()
            .find(|segment| segment["kind"] == "exercise")
            .unwrap();
        let code = exercise["code"].as_str().unwrap();
        assert!(code.contains("TODO") && !code.contains("do_push"), "{code}");
    }

    #[test]
    fn bundles_help_and_measurements() {
        let fixture = Fixture::vector();
        fixture.file(
            "vector/push/section.toml",
            "title = \"push\"\nsummary = \"\"\nhints = [\"Use `grow`.\"]\nanimation = \"push\"",
        );
        fixture.file("vector/push/measure.py", "time_push()\n");
        let spec = fixture.spec(vec![fixture.topic(&["push", "pop"])]);
        let json = serde_json::to_value(build_bundle(&spec).unwrap()).unwrap();
        assert_eq!(json["topics"][0]["part"], "Data structures");
        let push = &json["topics"][0]["sections"][0];
        assert_eq!(push["hintsHtml"][0], "<p>Use <code>grow</code>.</p>\n");
        assert_eq!(push["animation"], "push");
        assert!(
            push["answer"]["python"]
                .as_str()
                .unwrap()
                .contains("do_push()")
        );
        assert!(
            push["measure"]["python"]
                .as_str()
                .unwrap()
                .contains("time_push()")
        );
        let pop = &json["topics"][0]["sections"][1];
        assert_eq!(pop["hintsHtml"][0], "<p>Try it.</p>\n");
        assert_eq!(pop["measure"], serde_json::json!({}));
        assert!(pop["animation"].is_null());
    }

    #[test]
    fn bundles_questions() {
        let fixture = Fixture::vector();
        let section = |choices: &str| {
            format!(
                "title = \"grow\"\nsummary = \"\"\nhints = [\"Try it.\"]\n\n[[questions]]\nquestion = \"Why `2`?\"\nchoices = {choices}\nexplanation = \"So.\""
            )
        };
        let spec = fixture.spec(vec![fixture.topic(&["grow"])]);
        fixture.file("vector/grow/section.toml", &section("[\"a\", \"b\"]"));
        let json = serde_json::to_value(build_bundle(&spec).unwrap()).unwrap();
        assert_eq!(
            json["topics"][0]["sections"][0]["questions"],
            serde_json::json!([{
                "questionHtml": "<p>Why <code>2</code>?</p>\n",
                "choicesHtml": ["<p>a</p>\n", "<p>b</p>\n"],
                "explanationHtml": "<p>So.</p>\n",
            }])
        );

        for choices in ["[\"a\"]", "[\"a\", \"a \"]", "[\"a\", \"\"]"] {
            fixture.file("vector/grow/section.toml", &section(choices));
            let error = build_bundle(&spec).unwrap_err();
            assert!(
                format!("{error:#}").contains("two different choices"),
                "{error:#}"
            );
        }
    }

    #[test]
    fn rejects_duplicate_topics() {
        let fixture = Fixture::vector();
        let topics = vec![fixture.topic(&["grow"]), fixture.topic(&["grow"])];
        let error = build_bundle(&fixture.spec(topics)).unwrap_err();
        assert!(
            format!("{error:#}").contains("duplicate topic"),
            "{error:#}"
        );
    }

    #[test]
    fn topics_build_on_earlier_ones_only() {
        let fixture = Fixture::vector();
        for other in ["vector", "stack"] {
            fixture.file(
                "vector/topic.toml",
                &format!("title = \"T\"\nsummary = \"\"\npart = \"P\"\nafter = [\"{other}\"]"),
            );
            let error = build_bundle(&fixture.spec(vec![fixture.topic(&["grow"])])).unwrap_err();
            assert!(
                error.to_string().contains("must come before it"),
                "{error:#}"
            );
        }
    }

    #[test]
    fn folds_what_follows_the_task() {
        let html = render_description("Look.\n\n### Your task\n\nDo it.\n\n### Cost\n\nO(1)\n");
        let (visible, more) = html.split_once("<details").unwrap();
        assert!(visible.contains("Do it."), "{html}");
        assert!(
            more.contains("<summary>Good to know: Cost</summary>"),
            "{html}"
        );
        assert!(more.contains("<p>O(1)</p>"), "{html}");
    }

    #[test]
    fn renders_tables() {
        let html = render_markdown("| a | b |\n|---|---|\n| 1 | 2 |\n");
        assert!(html.contains("<table>"), "{html}");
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
