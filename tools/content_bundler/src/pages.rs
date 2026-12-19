//! The pages of the web site: one for each section, so that its address works on any
//! static host, without rules for the server.
//!
//! All pages are the same as the start page, index.html, except for their `<head>`:
//! the title and the description, which search engines and messengers show, and the
//! base of all relative addresses.

use std::iter;
use std::path::PathBuf;

use anyhow::{Result, ensure};
use serde::Deserialize;

/// The parts of `lessons.json` that the pages need.
#[derive(Debug, Deserialize)]
pub struct Lessons {
    topics: Vec<Topic>,
}

#[derive(Debug, Deserialize)]
struct Topic {
    id: String,
    title: String,
    summary: String,
    sections: Vec<Section>,
}

#[derive(Debug, Deserialize)]
struct Section {
    id: String,
    title: String,
    summary: String,
    formerly: Vec<String>,
}

const BASE: &str = "<base href=\"./\" />";
const TITLE: &str = "<title>cs-study</title>";
const DESCRIPTION: &str = "content=\"Computer science in small programs\"";

/// Returns the path and the text of the page for each topic and each section. A section
/// also has a page for each of its former ids, so that old links still work.
pub fn pages(index: &str, lessons: &Lessons) -> Result<Vec<(PathBuf, String)>> {
    for part in [BASE, TITLE, DESCRIPTION] {
        ensure!(
            index.matches(part).count() == 1,
            "index.html must contain this once: {part}"
        );
    }
    let page = |base: &str, title: &str, description: &str| {
        index
            .replace(BASE, &format!("<base href=\"{base}\" />"))
            .replace(
                TITLE,
                &format!("<title>{} - cs-study</title>", escape(title)),
            )
            .replace(DESCRIPTION, &format!("content=\"{}\"", escape(description)))
    };
    let mut pages = Vec::new();
    for topic in &lessons.topics {
        pages.push((
            PathBuf::from(&topic.id).join("index.html"),
            page("../", &topic.title, &topic.summary),
        ));
        for section in &topic.sections {
            let title = format!("{} - {}", section.title, topic.title);
            for id in iter::once(&section.id).chain(&section.formerly) {
                pages.push((
                    PathBuf::from(&topic.id).join(id).join("index.html"),
                    page("../../", &title, &section.summary),
                ));
            }
        }
    }
    Ok(pages)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = "<base href=\"./\" /><title>cs-study</title>\
        <meta name=\"description\" content=\"Computer science in small programs\" />";

    fn lessons() -> Lessons {
        serde_json::from_str(
            r#"{"topics": [{"id": "vector", "title": "Vector", "summary": "Arrays",
                "sections": [{"id": "push", "title": "push: <T> & more", "summary": "\"Add\"",
                "formerly": ["append"]}]}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn writes_a_page_for_each_topic_and_section() {
        let pages = pages(INDEX, &lessons()).unwrap();
        let [
            (topic_path, topic),
            (section_path, section),
            (former_path, former),
        ] = pages.as_slice()
        else {
            panic!("expected three pages: {pages:?}");
        };
        assert_eq!(topic_path, &PathBuf::from("vector/index.html"));
        assert!(topic.contains("<base href=\"../\" /><title>Vector - cs-study</title>"));
        assert!(topic.contains("content=\"Arrays\""));
        assert_eq!(section_path, &PathBuf::from("vector/push/index.html"));
        assert!(section.contains("<base href=\"../../\" />"));
        assert!(section.contains("<title>push: &lt;T&gt; &amp; more - Vector - cs-study</title>"));
        assert!(section.contains("content=\"&quot;Add&quot;\""));
        assert_eq!(former_path, &PathBuf::from("vector/append/index.html"));
        assert_eq!(former, section);
    }

    #[test]
    fn rejects_an_index_without_a_base() {
        let error = pages("<title>cs-study</title>", &lessons()).unwrap_err();
        assert!(error.to_string().contains("<base"), "{error}");
    }
}
