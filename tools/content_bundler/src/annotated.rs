//! Source files annotated with directives (see [`Language::directive`]).
//!
//! A topic's base file (`base.py`, `base.rs`) is split into parts. Each part
//! starts with one of these directives and lasts until the next one:
//!
//! * `provided <label>`: code that is always folded;
//! * `baseline <label>`: code that is folded except in sections that set
//!   `show_baseline`;
//! * `show`: code that is always visible;
//! * `sections`: the place, and with its indentation the level, where the code of
//!   the sections goes. Must be the last line.
//!
//! A line `include <path>` is replaced with another file before that (see
//! `topic`), so that topics can share parts.
//!
//! In a section's code file (`code.py`, `code.rs`) the lines between `begin` and
//! `end` are the solution, which students have to write themselves. They find a
//! placeholder there. If students should correct a wrong solution instead, the
//! lines between `bug` and `begin` are that wrong solution.

use anyhow::{Context, Result, bail, ensure};

use crate::language::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    Provided,
    Baseline,
    Shown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BasePart {
    pub kind: PartKind,
    /// Empty for [`PartKind::Shown`].
    pub label: String,
    pub code: String,
}

/// A parsed base file.
#[derive(Debug, PartialEq, Eq)]
pub struct Base {
    pub parts: Vec<BasePart>,
    /// Indentation of the sections' code.
    pub indent: String,
}

pub fn parse_base(language: &Language, text: &str) -> Result<Base> {
    let mut parts: Vec<BasePart> = Vec::new();
    let mut indent: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        ensure!(
            indent.is_none() || line.trim().is_empty(),
            "line {number}: `sections` must be the last line"
        );
        let Some(directive) = language.directive(line) else {
            let part = parts
                .last_mut()
                .with_context(|| format!("line {number}: expected a directive first"))?;
            part.code.push_str(line);
            part.code.push('\n');
            continue;
        };
        let (name, label) = directive.split_once(' ').unwrap_or((directive, ""));
        let kind = match name {
            "provided" => PartKind::Provided,
            "baseline" => PartKind::Baseline,
            "show" => PartKind::Shown,
            "sections" => {
                let width = line.len() - line.trim_start().len();
                indent = Some(line[..width].to_owned());
                continue;
            }
            _ => bail!("line {number}: unknown directive `{directive}`"),
        };
        ensure!(
            label.is_empty() == (kind == PartKind::Shown),
            "line {number}: `provided` and `baseline` need a label, `show` has none"
        );
        parts.push(BasePart {
            kind,
            label: label.trim().to_owned(),
            code: String::new(),
        });
    }
    Ok(Base {
        parts,
        indent: indent.context("there is no `sections` directive")?,
    })
}

/// A parsed section code file.
#[derive(Debug, PartialEq, Eq)]
pub struct SectionCode {
    /// The complete code.
    pub solution: String,
    /// The code with a placeholder or a wrong solution instead of the part
    /// students write, or `None` if the file has no `begin` and `end`.
    pub starter: Option<String>,
    /// The size of the exercise: how many lines of the solution the starter lacks.
    /// Blank lines, comments and lines with only closing brackets do not count.
    pub lines_to_write: usize,
}

pub fn parse_section_code(language: &Language, text: &str) -> Result<SectionCode> {
    enum State {
        Before,
        Bug,
        Inside,
        After,
    }
    let mut state = State::Before;
    let mut solution = String::new();
    let mut starter = String::new();
    let mut missing: Vec<&str> = Vec::new();
    let mut wrong: Vec<&str> = Vec::new();
    for (index, line) in text.trim().lines().enumerate() {
        let number = index + 1;
        match (language.directive(line), &state) {
            (None, State::Inside) => {
                push_line(&mut solution, line);
                missing.push(line.trim());
            }
            (None, State::Bug) => {
                push_line(&mut starter, line);
                wrong.push(line.trim());
            }
            (None, _) => {
                push_line(&mut solution, line);
                push_line(&mut starter, line);
            }
            (Some("begin"), State::Before) => {
                let indent = &line[..line.len() - line.trim_start().len()];
                for placeholder in language.placeholder {
                    push_line(&mut starter, &format!("{indent}{placeholder}"));
                }
                state = State::Inside;
            }
            (Some("bug"), State::Before) => state = State::Bug,
            (Some("begin"), State::Bug) => state = State::Inside,
            (Some("end"), State::Inside) => state = State::After,
            (Some(directive), _) => bail!("line {number}: unexpected directive `{directive}`"),
        }
    }
    // What the wrong solution has already does not have to be written.
    for line in wrong {
        if let Some(index) = missing.iter().position(|other| *other == line) {
            missing.swap_remove(index);
        }
    }
    missing.retain(|line| {
        !line.starts_with(language.comment) && line.contains(|c: char| !"()[]{};,".contains(c))
    });
    Ok(SectionCode {
        solution,
        lines_to_write: missing.len(),
        starter: match state {
            State::Before => None,
            State::Bug => bail!("`bug` without `begin`"),
            State::Inside => bail!("`begin` without `end`"),
            State::After => Some(starter),
        },
    })
}

fn push_line(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    fn python() -> &'static Language {
        Language::by_id("python").unwrap()
    }

    fn part(kind: PartKind, label: &str, code: &str) -> BasePart {
        BasePart {
            kind,
            label: label.to_owned(),
            code: code.to_owned(),
        }
    }

    #[test]
    fn splits_the_base_into_parts() {
        let text = "#: provided Helpers\nimport sys\n\n#: show\nclass A:\n    #: baseline The constructor\n    def f(self): ...\n\n    #: sections\n";
        let base = parse_base(python(), text).unwrap();
        assert_eq!(base.indent, "    ");
        assert_eq!(
            base.parts,
            [
                part(PartKind::Provided, "Helpers", "import sys\n\n"),
                part(PartKind::Shown, "", "class A:\n"),
                part(
                    PartKind::Baseline,
                    "The constructor",
                    "    def f(self): ...\n\n"
                ),
            ]
        );
    }

    #[test]
    fn rejects_malformed_bases() {
        for (text, message) in [
            ("x = 1\n#: sections\n", "expected a directive first"),
            ("#: show\nx = 1\n", "no `sections` directive"),
            ("#: sections\nx = 1\n", "must be the last line"),
            ("#: hide\n#: sections\n", "unknown directive"),
            ("#: provided\n#: sections\n", "need a label"),
            ("#: show this\n#: sections\n", "`show` has none"),
        ] {
            let error = parse_base(python(), text).unwrap_err();
            assert!(
                format!("{error:#}").contains(message),
                "{text:?}: {error:#}"
            );
        }
    }

    #[test]
    fn replaces_the_solution_in_the_starter() {
        let text = "\ndef f():\n    \"\"\"Docs.\"\"\"\n    #: begin\n    x = 1\n    return x\n    #: end\n";
        let code = parse_section_code(python(), text).unwrap();
        assert_eq!(
            code.solution,
            "def f():\n    \"\"\"Docs.\"\"\"\n    x = 1\n    return x\n"
        );
        assert_eq!(
            code.starter.unwrap(),
            "def f():\n    \"\"\"Docs.\"\"\"\n    # TODO: write your code here\n    pass\n"
        );
    }

    #[test]
    fn the_starter_can_be_a_wrong_solution() {
        let text = "def f():\n    #: bug\n    return 1\n    #: begin\n    return 2\n    #: end\n";
        let code = parse_section_code(python(), text).unwrap();
        assert_eq!(code.solution, "def f():\n    return 2\n");
        assert_eq!(code.starter.unwrap(), "def f():\n    return 1\n");
    }

    #[test]
    fn counts_the_lines_to_write() {
        let count = |id, text| {
            let language = Language::by_id(id).unwrap();
            parse_section_code(language, text).unwrap().lines_to_write
        };
        let python = "def f():\n    y = 2\n    #: begin\n    # Why.\n    x = 1\n\n    return x\n    #: end\n";
        assert_eq!(count("python", python), 2);
        let rust =
            "fn f() {\n    //: begin\n    for x in y {\n        g(x);\n    }\n    //: end\n}\n";
        assert_eq!(count("rust", rust), 2);
        let bug = "#: bug\na = 1\nb = 1\n#: begin\na = 1\na = 1\nb = 2\n#: end\n";
        assert_eq!(count("python", bug), 2);
        assert_eq!(count("python", "print(1)\n"), 0);
    }

    #[test]
    fn code_without_directives_has_no_starter() {
        let code = parse_section_code(python(), "print(1)\n").unwrap();
        assert_eq!(code.solution, "print(1)\n");
        assert_eq!(code.starter, None);
    }

    #[test]
    fn rejects_misplaced_directives() {
        for text in [
            "#: begin\nx = 1\n",
            "#: end\n",
            "#: begin\n#: begin\n#: end\n",
            "#: begin\n#: end\n#: begin\n#: end\n",
            "#: start\n",
            "#: bug\nx = 1\n",
            "#: bug\n#: end\n",
        ] {
            assert!(parse_section_code(python(), text).is_err(), "{text:?}");
        }
    }
}
