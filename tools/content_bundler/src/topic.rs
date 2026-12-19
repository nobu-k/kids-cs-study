//! Loading topics and assembling the program of each section.
//!
//! A topic is a directory with
//!
//! ```text
//! topic.toml             title, summary, part, after, independent
//! base.py, base.rs       (optional) code shared by all sections, see `annotated`
//! helpers.py, helpers.rs (optional) functions used by the tests of all sections
//! <section>/
//!     section.toml       title, summary, hints, needs, show_baseline, animation,
//!                        questions, formerly
//!     README.md          the description
//!     code.py, code.rs   the section's code, see `annotated`
//!     tests.py, tests.rs the tests of an exercise
//!     measure.py, measure.rs (optional) a program that measures the section's code
//! ```
//!
//! A section's program consists of the base, the code of the other sections it
//! builds on, the section's own code and its tests. Everything but the section's
//! own code is folded in the UI, so students see only what they work on. To
//! measure the code, the UI replaces the tests with the section's measurements.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::annotated::{Base, PartKind, SectionCode, parse_base, parse_section_code};
use crate::language::{LANGUAGES, Language};
use crate::{TopicSpec, is_valid_id, read, read_optional};

/// A piece of a program, as presented in the UI. The program is the
/// concatenation of its segments.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub kind: SegmentKind,
    /// Describes a segment that can be folded; empty for one that cannot.
    pub label: String,
    /// Whether the segment is folded at first.
    pub collapsed: bool,
    pub code: String,
}

/// The label of the segment with the tests, which is folded at first.
const TESTS_LABEL: &str = "Tests that check your code when you press Run (click to read them)";

/// How many lines students have to write in a section at most. They should be able to
/// finish a section in a short break.
const MAX_LINES_TO_WRITE: usize = 12;

/// How many words of the description are visible at most, without code and tables.
const MAX_WORDS_TO_READ: usize = 180;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentKind {
    /// Read-only code.
    Provided,
    /// The code students edit. Every program has exactly one such segment.
    Exercise,
    /// Read-only tests of the exercise.
    Tests,
}

/// Whether a program contains the code students start with or the solution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Starter,
    Solution,
    /// The solution with the measurements instead of the tests.
    Measure,
}

/// The code at the end of a program that runs its tests or its measurements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Harness {
    pub tests: String,
    pub measure: String,
}

/// Contents of `topic.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopicMeta {
    pub title: String,
    pub summary: String,
    /// The part of the course, e.g. "Puzzles". The UI groups the topics by it.
    pub part: String,
    /// The topics that this one builds on. The UI suggests to do them first.
    #[serde(default)]
    pub after: Vec<String>,
    /// Whether the sections do not build on each other. Then a program contains
    /// only the sections that its section `needs`.
    #[serde(default)]
    pub independent: bool,
}

/// Contents of `section.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionMeta {
    pub title: String,
    pub summary: String,
    /// Sections whose code this section's code or tests use. Only matters for
    /// sections that come later in the topic, unless the topic is `independent`:
    /// earlier ones are always included.
    #[serde(default)]
    pub needs: Vec<String>,
    /// Whether to unfold the `baseline` parts of the base.
    #[serde(default)]
    pub show_baseline: bool,
    /// Hints in Markdown, which students can reveal one after the other.
    #[serde(default)]
    pub hints: Vec<String>,
    /// The id of an animation in //web:src/animation/catalog.ts.
    pub animation: Option<String>,
    /// Questions that the UI asks some days after a student has solved the section.
    #[serde(default)]
    pub questions: Vec<Question>,
    /// Ids that the section had before, or those of sections that it replaces. Their
    /// addresses lead to this section.
    #[serde(default)]
    pub formerly: Vec<String>,
}

/// A question with answers to choose from. All texts are Markdown.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: String,
    /// The first one is right. The UI mixes them.
    pub choices: Vec<String>,
    /// Why this is the right answer.
    pub explanation: String,
}

impl Question {
    fn validate(&self) -> Result<()> {
        let choices: HashSet<_> = self.choices.iter().map(|choice| choice.trim()).collect();
        ensure!(
            choices.len() >= 2 && choices.len() == self.choices.len() && !choices.contains(""),
            "the question `{}` needs at least two different choices",
            self.question
        );
        ensure!(
            !self.question.trim().is_empty() && !self.explanation.trim().is_empty(),
            "a question needs a text and an explanation"
        );
        Ok(())
    }
}

#[derive(Debug)]
pub struct Topic {
    pub id: String,
    pub meta: TopicMeta,
    pub sections: Vec<Section>,
    code: BTreeMap<&'static str, TopicCode>,
}

#[derive(Debug)]
struct TopicCode {
    base: Option<Base>,
    helpers: Option<String>,
}

#[derive(Debug)]
pub struct Section {
    pub id: String,
    pub meta: SectionMeta,
    /// The description, in Markdown.
    pub readme: String,
    code: BTreeMap<&'static str, SectionFiles>,
}

#[derive(Debug)]
struct SectionFiles {
    code: SectionCode,
    tests: Option<String>,
    measure: Option<String>,
}

impl Topic {
    pub fn load(spec: &TopicSpec) -> Result<Self> {
        Self::load_impl(spec).with_context(|| format!("in topic `{}`", spec.id))
    }

    fn load_impl(spec: &TopicSpec) -> Result<Self> {
        ensure!(
            is_valid_id(&spec.id),
            "invalid id: use lowercase ASCII letters, digits and underscores"
        );
        ensure!(!spec.sections.is_empty(), "a topic needs a section");
        let meta: TopicMeta = read_toml(&spec.dir.join("topic.toml"))?;
        ensure!(!meta.title.trim().is_empty(), "the title is empty");
        ensure!(!meta.part.trim().is_empty(), "the part is empty");

        let mut sections = Vec::with_capacity(spec.sections.len());
        let mut ids = HashSet::new();
        for id in &spec.sections {
            ensure!(ids.insert(id.as_str()), "duplicate section `{id}`");
            let section = Section::load(id, &spec.dir.join(id))
                .with_context(|| format!("in section `{id}`"))?;
            ensure!(
                !section.is_exercise() || !section.meta.hints.is_empty(),
                "section `{id}` is an exercise, so it needs hints"
            );
            for question in &section.meta.questions {
                question
                    .validate()
                    .with_context(|| format!("in section `{id}`"))?;
            }
            sections.push(section);
        }

        let languages: Vec<_> = sections[0].code.keys().copied().collect();
        for section in &sections {
            ensure!(
                section.code.keys().eq(&languages),
                "all sections must have code for the same languages, but `{}` and `{}` do not",
                sections[0].id,
                section.id
            );
            for id in &section.meta.formerly {
                ensure!(
                    is_valid_id(id) && !ids.contains(id.as_str()),
                    "section `{}` was formerly `{id}`, which is invalid or another section",
                    section.id
                );
            }
            for need in &section.meta.needs {
                ensure!(
                    ids.contains(need.as_str()),
                    "section `{}` needs the unknown section `{need}`",
                    section.id
                );
            }
        }

        let mut code = BTreeMap::new();
        for language in LANGUAGES {
            if !languages.contains(&language.id) {
                continue;
            }
            let base_path = spec.dir.join(format!("base.{}", language.extension));
            let base = read_optional(&base_path)?
                .map(|text| parse_base(language, &resolve_includes(language, &text, &spec.dir)?))
                .transpose()
                .with_context(|| format!("invalid {}", base_path.display()))?;
            let helpers = read_optional(&spec.dir.join(format!("helpers.{}", language.extension)))?
                .map(|text| resolve_includes(language, &text, &spec.dir))
                .transpose()?;
            code.insert(language.id, TopicCode { base, helpers });
        }
        Ok(Self {
            id: spec.id.clone(),
            meta,
            sections,
            code,
        })
    }

    /// The program of the section at `index`. It ends with the code from `harness`.
    pub fn program(
        &self,
        index: usize,
        language: &Language,
        variant: Variant,
        harness: &Harness,
    ) -> Result<Vec<Segment>> {
        let section = &self.sections[index];
        let files = section
            .code
            .get(language.id)
            .with_context(|| format!("section `{}` has no {} code", section.id, language.id))?;
        let topic_code = &self.code[language.id];

        let mut segments = Vec::new();
        let mut indent = "";
        if let Some(base) = &topic_code.base {
            indent = &base.indent;
            segments.extend(base.parts.iter().map(|part| Segment {
                kind: SegmentKind::Provided,
                label: part.label.clone(),
                collapsed: match part.kind {
                    PartKind::Provided => true,
                    PartKind::Baseline => !section.meta.show_baseline,
                    PartKind::Shown => false,
                },
                code: part.code.clone(),
            }));
        }
        let (earlier, later) = self.provided_sections(index);
        for (label, ids) in [
            ("From earlier sections", earlier),
            ("Provided for now, covered in a later section", later),
        ] {
            if ids.is_empty() {
                continue;
            }
            let names: Vec<_> = ids.iter().map(|&i| self.sections[i].id.as_str()).collect();
            let code: String = ids
                .iter()
                .map(|&i| &self.sections[i].code[language.id].code.solution)
                .map(|solution| indented(solution, indent) + "\n")
                .collect();
            segments.push(Segment {
                kind: SegmentKind::Provided,
                label: format!("{label}: {}", names.join(", ")),
                collapsed: true,
                code,
            });
        }

        let code = match variant {
            Variant::Solution | Variant::Measure => &files.code.solution,
            Variant::Starter => files.code.starter.as_ref().unwrap_or(&files.code.solution),
        };
        segments.push(Segment {
            kind: SegmentKind::Exercise,
            label: String::new(),
            collapsed: false,
            code: indented(code, indent),
        });

        if variant == Variant::Measure {
            segments.push(Segment {
                kind: SegmentKind::Tests,
                label: String::new(),
                collapsed: true,
                code: self
                    .measurements(index, language, harness)
                    .context("the section has no measurements")?,
            });
        } else if let Some(tests) = &files.tests {
            let pieces = [
                Some(tests.as_str()),
                topic_code.helpers.as_deref(),
                Some(harness.tests.as_str()),
            ];
            segments.push(Segment {
                kind: SegmentKind::Tests,
                label: TESTS_LABEL.to_owned(),
                collapsed: true,
                code: joined(
                    language,
                    pieces.into_iter().flatten().filter(|code| !code.is_empty()),
                ),
            });
        }
        Ok(segments)
    }

    /// The code that measures the section at `index`, if there is any. It takes
    /// the place of the tests in the section's program.
    pub fn measurements(
        &self,
        index: usize,
        language: &Language,
        harness: &Harness,
    ) -> Option<String> {
        let files = self.sections[index].code.get(language.id)?;
        let measure = files.measure.as_deref()?;
        Some(joined(language, [measure, harness.measure.as_str()]))
    }

    /// The code that a student could have written in the section at `index`, or
    /// `None` if the section is not an exercise.
    pub fn answer(&self, index: usize, language: &Language) -> Option<String> {
        let code = &self.sections[index].code.get(language.id)?.code;
        code.starter.as_ref()?;
        let base = self.code[language.id].base.as_ref();
        Some(indented(
            &code.solution,
            base.map_or("", |base| base.indent.as_str()),
        ))
    }

    /// The other sections whose code the program of the section at `index`
    /// includes: the exercises before it, and all others that are needed. If the
    /// topic is `independent`, only those that are needed.
    fn provided_sections(&self, index: usize) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let first = if self.meta.independent { index } else { 0 };
        // A section without an exercise is a complete program, e.g. a demonstration at
        // the end of a topic. Nothing else builds on it.
        let mut earlier: BTreeSet<usize> = (first..index)
            .filter(|&i| self.sections[i].is_exercise())
            .collect();
        let mut pending: Vec<usize> = earlier.iter().copied().chain([index]).collect();
        while let Some(current) = pending.pop() {
            for need in &self.sections[current].meta.needs {
                let needed = self.position(need).expect("checked when loading");
                if needed != index && earlier.insert(needed) {
                    pending.push(needed);
                }
            }
        }
        let later = earlier.split_off(&index);
        (earlier, later)
    }

    /// Whether the sections have code for `language`.
    pub fn has_language(&self, language: &Language) -> bool {
        self.code.contains_key(language.id)
    }

    /// The index of the section with the given id.
    pub fn position(&self, section: &str) -> Option<usize> {
        self.sections
            .iter()
            .position(|candidate| candidate.id == section)
    }
}

impl Section {
    /// Whether there is something to write. If not, the section shows a complete
    /// program.
    fn is_exercise(&self) -> bool {
        self.code.values().any(|files| files.code.starter.is_some())
    }

    fn load(id: &str, dir: &Path) -> Result<Self> {
        ensure!(
            is_valid_id(id),
            "invalid id: use lowercase ASCII letters, digits and underscores"
        );
        let meta: SectionMeta = read_toml(&dir.join("section.toml"))?;
        ensure!(!meta.title.trim().is_empty(), "the title is empty");
        let mut code = BTreeMap::new();
        for language in LANGUAGES {
            let path = dir.join(format!("code.{}", language.extension));
            let Some(text) = read_optional(&path)? else {
                continue;
            };
            let section_code = parse_section_code(language, &text)
                .with_context(|| format!("invalid {}", path.display()))?;
            ensure!(
                section_code.lines_to_write <= MAX_LINES_TO_WRITE,
                "{}: students would have to write {} lines, but at most {MAX_LINES_TO_WRITE} are \
                 allowed; split the section, or provide a part of the code",
                path.display(),
                section_code.lines_to_write
            );
            let tests = read_optional(&dir.join(format!("tests.{}", language.extension)))?;
            ensure!(
                section_code.starter.is_some() == tests.is_some(),
                "{}: an exercise needs both `begin`/`end` directives and tests",
                path.display()
            );
            if let (Some(tests), "rust") = (&tests, language.id) {
                check_rust_tests_are_listed(tests)?;
            }
            let measure = read_optional(&dir.join(format!("measure.{}", language.extension)))?;
            code.insert(
                language.id,
                SectionFiles {
                    code: section_code,
                    tests,
                    measure,
                },
            );
        }
        ensure!(!code.is_empty(), "there is no code");
        let readme = read(&dir.join("README.md"))?;
        let words = words_to_read(split_description(&readme).0);
        ensure!(
            words <= MAX_WORDS_TO_READ,
            "README.md: students would have to read {words} words, but at most {MAX_WORDS_TO_READ} \
             are allowed; shorten the text, or move a part of it behind the task, where it is folded"
        );
        Ok(Self {
            id: id.to_owned(),
            meta,
            readme,
            code,
        })
    }
}

/// Splits a description behind the section about the task. What follows there, e.g. the
/// cost, is good to know, but not necessary for the task.
pub fn split_description(readme: &str) -> (&str, &str) {
    let mut offset = 0;
    let mut in_code = false;
    let mut in_task = false;
    for line in readme.split_inclusive('\n') {
        if line.starts_with("```") {
            in_code = !in_code;
        } else if !in_code && line.starts_with("### ") {
            if in_task {
                return readme.split_at(offset);
            }
            in_task = line.trim_end() == "### Your task";
        }
        offset += line.len();
    }
    (readme, "")
}

/// Counts the words of a Markdown text, without code blocks, tables and folded parts.
fn words_to_read(markdown: &str) -> usize {
    let mut words = 0;
    let mut in_code = false;
    let mut in_details = false;
    for line in markdown.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
        } else if line.starts_with("<details") || line.starts_with("</details") {
            in_details = line.starts_with("<details");
        } else if !in_code && !in_details && !line.starts_with('|') {
            words += line.split_whitespace().count();
        }
    }
    words
}

/// Replaces each `include <path>` directive with the contents of that file. The
/// path is relative to `dir`.
fn resolve_includes(language: &Language, text: &str, dir: &Path) -> Result<String> {
    let mut resolved = String::new();
    for line in text.lines() {
        let directive = language.directive(line);
        if let Some(path) = directive.and_then(|directive| directive.strip_prefix("include ")) {
            resolved.push_str(&read(&dir.join(path.trim()))?);
        } else {
            resolved.push_str(line);
            resolved.push('\n');
        }
    }
    Ok(resolved)
}

/// Rust tests run only if `main` lists them, and the compiler does not complain
/// about a forgotten one because unused code is allowed.
fn check_rust_tests_are_listed(tests: &str) -> Result<()> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let words: Vec<&str> = tests.split(|c| !is_name(c)).collect();
    for line in tests.lines() {
        let Some(rest) = line.strip_prefix("fn test_") else {
            continue;
        };
        let name = format!("test_{}", rest.split(|c| !is_name(c)).next().unwrap_or(""));
        let uses = words.iter().filter(|&&word| word == name).count();
        ensure!(uses > 1, "tests.rs: `{name}` is defined but never run");
    }
    Ok(())
}

/// Joins pieces of code, with the language's usual gap before each of them.
fn joined<'a>(language: &Language, pieces: impl IntoIterator<Item = &'a str>) -> String {
    let gap = "\n".repeat(language.blank_lines);
    pieces
        .into_iter()
        .map(|piece| format!("{gap}{}\n", piece.trim()))
        .collect()
}

fn indented(code: &str, indent: &str) -> String {
    code.lines()
        .map(|line| {
            if line.is_empty() {
                "\n".to_owned()
            } else {
                format!("{indent}{line}\n")
            }
        })
        .collect()
}

fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    toml::from_str(&read(path)?).with_context(|| format!("invalid {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    fn harness() -> Harness {
        Harness {
            tests: "run()".to_owned(),
            measure: "measure()".to_owned(),
        }
    }

    fn program(topic: &Topic, section: &str, variant: Variant) -> Vec<Segment> {
        topic
            .program(
                topic.position(section).unwrap(),
                Language::by_id("python").unwrap(),
                variant,
                &harness(),
            )
            .unwrap()
    }

    fn source(segments: &[Segment]) -> String {
        segments
            .iter()
            .map(|segment| segment.code.as_str())
            .collect()
    }

    fn labels(segments: &[Segment]) -> Vec<&str> {
        segments
            .iter()
            .map(|segment| segment.label.as_str())
            .collect()
    }

    #[test]
    fn assembles_the_program_of_a_section() {
        let fixture = Fixture::vector();
        let topic = Topic::load(&fixture.topic(&["push", "pop", "grow"])).unwrap();
        let segments = program(&topic, "pop", Variant::Starter);
        assert_eq!(
            labels(&segments),
            [
                "",
                "Constructor",
                "From earlier sections: push",
                "Provided for now, covered in a later section: grow",
                "",
                TESTS_LABEL
            ]
        );
        assert_eq!(
            source(&segments),
            "class V:
    def __init__(self): ...

    def push(self):
        do_push()

    def grow(self):
        do_grow()

    def pop(self):
        # TODO: write your code here
        pass


test pop


helpers


run()
"
        );
        assert_eq!(segments[4].kind, SegmentKind::Exercise);
        assert_eq!(segments[5].kind, SegmentKind::Tests);
        let collapsed: Vec<_> = segments.iter().map(|segment| segment.collapsed).collect();
        assert_eq!(collapsed, [false, true, true, true, false, true]);
    }

    #[test]
    fn the_solution_variant_contains_the_solution() {
        let fixture = Fixture::vector();
        let topic = Topic::load(&fixture.topic(&["push", "pop", "grow"])).unwrap();
        let solution = source(&program(&topic, "pop", Variant::Solution));
        assert!(solution.contains("        do_pop()\n"), "{solution}");
        assert!(!solution.contains("TODO"), "{solution}");
    }

    #[test]
    fn measurements_replace_the_tests() {
        let fixture = Fixture::vector();
        fixture.file("vector/pop/measure.py", "time_pop()\n");
        let topic = Topic::load(&fixture.topic(&["push", "pop", "grow"])).unwrap();
        let measured = source(&program(&topic, "pop", Variant::Measure));
        assert!(
            measured.ends_with("        do_pop()\n\n\ntime_pop()\n\n\nmeasure()\n"),
            "{measured}"
        );
        let python = Language::by_id("python").unwrap();
        assert_eq!(topic.measurements(0, python, &harness()), None);
    }

    #[test]
    fn the_answer_has_the_indentation_of_the_program() {
        let fixture = Fixture::vector();
        let topic = Topic::load(&fixture.topic(&["push", "pop", "grow"])).unwrap();
        let answer = topic.answer(1, Language::by_id("python").unwrap());
        assert_eq!(answer.unwrap(), "    def pop(self):\n        do_pop()\n");
    }

    #[test]
    fn sections_can_be_reordered() {
        let fixture = Fixture::vector();
        // push needs grow and pop needs push, wherever they are.
        let topic = Topic::load(&fixture.topic(&["pop", "grow", "push"])).unwrap();
        assert_eq!(
            labels(&program(&topic, "pop", Variant::Starter))[2],
            "Provided for now, covered in a later section: grow, push"
        );
        let grow = program(&topic, "grow", Variant::Starter);
        assert_eq!(labels(&grow)[2], "From earlier sections: pop");
        assert_eq!(
            labels(&grow)[3],
            "Provided for now, covered in a later section: push"
        );
        assert!(!source(&grow).contains("do_grow"));
        assert_eq!(
            labels(&program(&topic, "push", Variant::Starter))[2],
            "From earlier sections: pop, grow"
        );
    }

    #[test]
    fn later_sections_do_not_contain_complete_programs() {
        let fixture = Fixture::vector();
        fixture.file("vector/demo/code.py", "print(\"demo\")\n");
        fixture.file("vector/demo/README.md", "Look.\n");
        fixture.file(
            "vector/demo/section.toml",
            "title = \"Demo\"\nsummary = \"\"",
        );
        let topic = Topic::load(&fixture.topic(&["grow", "demo", "push"])).unwrap();
        let push = program(&topic, "push", Variant::Starter);
        assert_eq!(labels(&push)[2], "From earlier sections: grow");
    }

    #[test]
    fn independent_sections_contain_only_what_they_need() {
        let fixture = Fixture::vector();
        fixture.file(
            "vector/topic.toml",
            "title = \"V\"\nsummary = \"\"\npart = \"P\"\nindependent = true",
        );
        let topic = Topic::load(&fixture.topic(&["grow", "push", "pop"])).unwrap();
        // pop needs push, which needs grow.
        let pop = program(&topic, "pop", Variant::Starter);
        assert_eq!(labels(&pop)[2], "From earlier sections: grow, push");
        // grow can be used on its own.
        fixture.file(
            "vector/push/section.toml",
            "title = \"Push\"\nsummary = \"\"\nhints = [\"Try it.\"]",
        );
        let topic = Topic::load(&fixture.topic(&["grow", "push"])).unwrap();
        let push = program(&topic, "push", Variant::Starter);
        assert_eq!(labels(&push), ["", "Constructor", "", TESTS_LABEL]);
    }

    #[test]
    fn show_baseline_unfolds_the_baseline() {
        let fixture = Fixture::vector();
        fixture.file(
            "vector/push/section.toml",
            "title = \"Push\"\nsummary = \"\"\nneeds = [\"grow\"]\nshow_baseline = true\nhints = [\"Try it.\"]",
        );
        let topic = Topic::load(&fixture.topic(&["push", "grow"])).unwrap();
        let segments = program(&topic, "push", Variant::Starter);
        assert_eq!(segments[1].label, "Constructor");
        assert!(!segments[1].collapsed);
    }

    #[test]
    fn bases_can_include_shared_files() {
        let fixture = Fixture::vector();
        fixture.file("shared/array.py", "#: provided Array\nclass Array: ...\n");
        fixture.file(
            "vector/base.py",
            "#: include ../shared/array.py\n\n#: show\nclass V:\n    #: sections\n",
        );
        let topic = Topic::load(&fixture.topic(&["grow"])).unwrap();
        let segments = program(&topic, "grow", Variant::Starter);
        assert_eq!(segments[0].label, "Array");
        assert_eq!(segments[0].code, "class Array: ...\n\n");
    }

    #[test]
    fn rejects_inconsistent_topics() {
        let check = |sections: &[&str], change: (&str, &str), message: &str| {
            let fixture = Fixture::vector();
            fixture.file(change.0, change.1);
            let error = Topic::load(&fixture.topic(sections)).unwrap_err();
            assert!(format!("{error:#}").contains(message), "{error:#}");
        };
        let unchanged = ("unrelated", "");
        check(&[], unchanged, "needs a section");
        check(&["push"], unchanged, "unknown section `grow`");
        check(&["grow", "grow"], unchanged, "duplicate section");
        check(&["grow", "missing"], unchanged, "section.toml");
        check(
            &["grow"],
            ("vector/grow/code.py", "print(1)"),
            "needs both `begin`/`end`",
        );
        let long = format!("#: begin\n{}#: end\n", "grow()\n".repeat(13));
        check(
            &["grow"],
            ("vector/grow/code.py", &long),
            "would have to write 13 lines",
        );
        check(
            &["push", "grow"],
            ("vector/grow/code.rs", "fn main() {}"),
            "the same languages",
        );
        check(
            &["grow"],
            (
                "vector/grow/section.toml",
                "title = \"Grow\"\nsummary = \"\"",
            ),
            "needs hints",
        );
        check(
            &["grow"],
            ("vector/grow/section.toml", "title = \" \"\nsummary = \"\""),
            "title is empty",
        );
        check(
            &["grow"],
            ("vector/topic.toml", "title = \"V\"\nsumary = \"\""),
            "topic.toml",
        );
    }

    #[test]
    fn splits_a_description_behind_the_task() {
        let readme = "Look.\n\n```text\n### no\n```\n### Your task\n\nDo it.\n\n### Cost\n\nO(1)\n";
        let (visible, more) = split_description(readme);
        assert!(visible.ends_with("Do it.\n\n"), "{visible}");
        assert_eq!(more, "### Cost\n\nO(1)\n");
        assert_eq!(split_description("No task.\n"), ("No task.\n", ""));
    }

    #[test]
    fn counts_only_visible_words() {
        let text = "One two\n```text\na b c\n```\n| a | b |\n<details>\nx y\n</details>\nthree\n";
        assert_eq!(words_to_read(text), 3);
    }

    #[test]
    fn finds_rust_tests_that_never_run() {
        let listed = "fn test_a() {}\nfn main() { run_tests![test_a]; }";
        assert!(check_rust_tests_are_listed(listed).is_ok());
        let forgotten = "fn test_a() {}\nfn test_ab() {}\nfn main() { run_tests![test_ab]; }";
        let error = check_rust_tests_are_listed(forgotten).unwrap_err();
        assert!(error.to_string().contains("`test_a`"), "{error}");
    }
}
