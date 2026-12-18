/// Creates a deque with the given slots.
fn deque_with<T: Clone>(slots: &[Option<T>], front: usize, length: usize) -> Deque<T> {
    Deque {
        buffer: slots.into(),
        front,
        length,
    }
}

/// Creates a deque with the given elements.
fn deque_of<T: Clone>(values: &[T]) -> Deque<T> {
    let mut deque = Deque::new();
    for value in values {
        deque.push_back(value.clone());
    }
    deque
}

/// Returns a copy of all slots.
fn slots<T: Clone>(deque: &Deque<T>) -> Vec<Option<T>> {
    deque.buffer.to_vec()
}

/// Returns a copy of the elements, from the first to the last one.
fn elements<T: Clone>(deque: &Deque<T>) -> Vec<T> {
    let size = deque.buffer.len();
    (0..deque.length)
        .map(|i| deque.buffer[(deque.front + i) % size].clone())
        .map(|slot| slot.expect("a slot that should be in use is empty"))
        .collect()
}
