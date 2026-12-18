//: provided MinHeap: push(item), pop(), len(), as in the topic Binary heap
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Hands out the smallest item first.
struct MinHeap<T> {
    items: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> MinHeap<T> {
    fn new() -> Self {
        MinHeap {
            items: BinaryHeap::new(),
        }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    /// Adds `item`.
    fn push(&mut self, item: T) {
        self.items.push(Reverse(item));
    }

    /// Removes the smallest item and returns it, or `None` if there is none.
    fn pop(&mut self) -> Option<T> {
        self.items.pop().map(|Reverse(item)| item)
    }
}
