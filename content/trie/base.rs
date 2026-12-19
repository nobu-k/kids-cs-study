//: include ../shared/settings.rs

//: baseline Node (children by letter, is_word), Trie with the field root, new()
use std::collections::BTreeMap;

/// The place in the tree that you reach with certain letters.
#[derive(Default)]
struct Node {
    /// The next node for each letter that can follow, in alphabetical order.
    children: BTreeMap<char, Node>,
    /// Whether the letters on the way to this node are a complete word.
    is_word: bool,
}

/// A set of words. Words that begin alike share the nodes of their beginning.
pub struct Trie {
    /// The node for no letters at all. It always exists.
    root: Node,
}

impl Trie {
    /// Creates an empty trie.
    pub fn new() -> Self {
        Trie {
            root: Node::default(),
        }
    }
}

//: sections
