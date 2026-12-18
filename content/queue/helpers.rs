/// Creates a queue with the given slots.
fn queue_with<T: Clone>(slots: &[Option<T>], front: usize, length: usize) -> Queue<T> {
    Queue {
        buffer: slots.into(),
        front,
        length,
    }
}

/// Returns a copy of all slots.
fn slots<T: Clone>(queue: &Queue<T>) -> Vec<Option<T>> {
    queue.buffer.to_vec()
}
