//: include ../shared/settings.rs

//: baseline Field items, MinHeap::new(), h.len(), h.peek()
/// A binary heap: the smallest element is always the first to leave.
pub struct MinHeap<T> {
    /// A tree in a vector: the children of the element at position i are at the
    /// positions 2 * i + 1 and 2 * i + 2. No element is smaller than its parent.
    items: Vec<T>,
}

impl<T: Ord> MinHeap<T> {
    /// Creates an empty heap.
    pub fn new() -> Self {
        MinHeap { items: Vec::new() }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns the smallest element, or `None` if the heap is empty.
    pub fn peek(&self) -> Option<&T> {
        self.items.first()
    }
}

//: sections
