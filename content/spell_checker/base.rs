//: include ../shared/settings.rs

//: provided words_of(text), Node and make_trie(words), as in the chapter Trie
use std::collections::{BTreeMap, HashMap, HashSet};

/// Returns the words of `text` in small letters, without spaces and punctuation.
fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|letter: char| !letter.is_alphabetic())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The place in a trie that you reach with certain letters.
#[derive(Default)]
struct Node {
    children: BTreeMap<char, Node>,
    is_word: bool,
}

/// Returns the root of a trie that contains `words`.
fn make_trie(words: &[&str]) -> Node {
    let mut root = Node::default();
    for word in words {
        let mut node = &mut root;
        for letter in word.chars() {
            node = node.children.entry(letter).or_default();
        }
        node.is_word = true;
    }
    root
}

//: sections
