//: include ../shared/settings.rs

//: baseline Node with value, left and right, SearchTree with root, SearchTree::new()
use std::cmp::Ordering;
use std::collections::VecDeque;

/// A link to a node, or `None` if there is no node.
type Link<T> = Option<Box<Node<T>>>;

/// An element of a tree.
struct Node<T> {
    value: T,
    /// The child on the left. All elements on this side are smaller.
    left: Link<T>,
    /// The child on the right. All elements on this side are greater.
    right: Link<T>,
}

/// A binary search tree: an ordered collection without equal elements.
pub struct SearchTree<T> {
    /// The node at the top, or `None` if the tree is empty.
    root: Link<T>,
}

impl<T: Ord> SearchTree<T> {
    /// Creates an empty tree.
    pub fn new() -> Self {
        SearchTree { root: None }
    }
}

//: sections
