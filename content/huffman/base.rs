//: include ../shared/settings.rs

//: include ../shared/min_heap.rs

//: provided HashMap, Tree: a Leaf with a letter, or a Branch with a left and a right tree
use std::collections::HashMap;

/// The tree in which the ways to the letters are their codes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Tree {
    /// The end of a way through the tree: a letter.
    Leaf(char),
    /// A place where the way goes on to the left (0) or to the right (1).
    Branch(Box<Tree>, Box<Tree>),
}

//: sections
