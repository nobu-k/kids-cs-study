//! The programming languages sections can have code for.

/// How a language's code is stored and assembled.
#[derive(Debug, PartialEq, Eq)]
pub struct Language {
    /// Language id used in `lessons.json`.
    pub id: &'static str,
    /// Extension of the source files (`code.rs`, `tests.rs`, ...).
    pub extension: &'static str,
    /// Start of a line comment.
    pub comment: &'static str,
    /// What students find in place of the solution they have to write.
    pub placeholder: &'static [&'static str],
    /// Number of blank lines between top-level items.
    pub blank_lines: usize,
}

pub const LANGUAGES: &[Language] = &[
    Language {
        id: "python",
        extension: "py",
        comment: "#",
        placeholder: &["# TODO: write your code here", "pass"],
        blank_lines: 2,
    },
    Language {
        id: "rust",
        extension: "rs",
        comment: "//",
        placeholder: &["todo!(\"write your code here\")"],
        blank_lines: 1,
    },
];

impl Language {
    pub fn by_id(id: &str) -> Option<&'static Self> {
        LANGUAGES.iter().find(|language| language.id == id)
    }

    /// The directive on `line`, if any: a comment like `#: begin` or `//: begin`.
    pub fn directive<'a>(&self, line: &'a str) -> Option<&'a str> {
        line.trim_start()
            .strip_prefix(self.comment)?
            .strip_prefix(':')
            .map(str::trim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_directives() {
        let python = Language::by_id("python").unwrap();
        assert_eq!(python.directive("    #: begin"), Some("begin"));
        assert_eq!(python.directive("# begin"), None);
        let rust = Language::by_id("rust").unwrap();
        assert_eq!(
            rust.directive("//: provided Some code"),
            Some("provided Some code")
        );
        assert_eq!(rust.directive("/// Docs"), None);
        assert_eq!(rust.directive("x(); // a: b"), None);
    }
}
