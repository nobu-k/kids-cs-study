//: include ../shared/settings.rs

//: baseline Node, BalancedTree with root, BalancedTree::new(), height(link)
use std::cmp::Ordering;

/// A link to a node, or `None` if there is no node.
type Link<T> = Option<Box<Node<T>>>;

/// An element of a tree.
struct Node<T> {
    value: T,
    left: Link<T>,
    right: Link<T>,
    /// The number of levels of the tree whose root is this node.
    height: usize,
}

/// A search tree in which the two sides of each node have nearly the same height.
pub struct BalancedTree<T> {
    /// The node at the top, or `None` if the tree is empty.
    root: Link<T>,
}

impl<T: Ord> BalancedTree<T> {
    /// Creates an empty tree.
    pub fn new() -> Self {
        BalancedTree { root: None }
    }

    /// Returns the height of a tree, which may be empty.
    fn height(link: &Link<T>) -> usize {
        link.as_ref().map_or(0, |node| node.height)
    }
}

//: sections
