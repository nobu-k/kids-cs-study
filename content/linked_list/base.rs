//: include ../shared/settings.rs

//: baseline Node with value and next, LinkedList with head, LinkedList::new()
/// A link to a node, or `None` at the end of the list.
type Link<T> = Option<Box<Node<T>>>;

/// An element of a list.
struct Node<T> {
    value: T,
    next: Link<T>,
}

/// A chain of nodes. Each node owns the next one.
pub struct LinkedList<T> {
    /// The first node, or `None` if the list is empty.
    head: Link<T>,
}

impl<T> LinkedList<T> {
    /// Creates an empty list.
    pub fn new() -> Self {
        LinkedList { head: None }
    }
}

//: sections
