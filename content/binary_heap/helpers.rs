/// Creates a heap with the given items, without checking their order.
fn heap_with<T: Clone>(items: &[T]) -> MinHeap<T> {
    MinHeap {
        items: items.to_vec(),
    }
}

/// Checks that no element is smaller than its parent.
#[track_caller]
fn check_order<T: Ord + Debug>(heap: &MinHeap<T>) {
    for i in 1..heap.items.len() {
        let parent = (i - 1) / 2;
        let (item, above) = (&heap.items[i], &heap.items[parent]);
        if item < above {
            panic!(
                "{item:?} at position {i} is smaller than its parent {above:?} at position {parent}"
            );
        }
    }
}
