//: include ../shared/buffer.rs

//: baseline Fields buffer, front and length, Queue::new(), q.len()
/// A queue: the element that was added first is the first to leave.
pub struct Queue<T> {
    buffer: Buffer<T>,
    /// The slot of the first element. The others follow it. After the last slot,
    /// they continue in slot 0.
    front: usize,
    /// The number of elements.
    length: usize,
}

impl<T> Queue<T> {
    /// Creates an empty queue, with room for 4 elements.
    pub fn new() -> Self {
        Queue {
            buffer: allocate(4),
            front: 0,
            length: 0,
        }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.length
    }
}

//: sections
