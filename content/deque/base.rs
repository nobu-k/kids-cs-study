//: include ../shared/buffer.rs

//: baseline Fields buffer, front and length, Deque::new(), d.len()
/// A double-ended queue: elements can be added and removed at both ends.
pub struct Deque<T> {
    buffer: Buffer<T>,
    /// The slot of the first element. The others follow it. After the last slot,
    /// they continue in slot 0.
    front: usize,
    /// The number of elements.
    length: usize,
}

impl<T> Deque<T> {
    /// Creates an empty deque, with room for 4 elements.
    pub fn new() -> Self {
        Deque {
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

//: provided As in the queue: push_back(value), pop_front(), grow()
impl<T> Deque<T> {
    /// Adds `value` after the last element.
    pub fn push_back(&mut self, value: T) {
        if self.length == self.buffer.len() {
            self.grow();
        }
        let slot = (self.front + self.length) % self.buffer.len();
        self.buffer[slot] = Some(value);
        self.length += 1;
    }

    /// Removes the first element and returns it. Returns `None` if the deque is
    /// empty.
    pub fn pop_front(&mut self) -> Option<T> {
        if self.length == 0 {
            return None;
        }
        let value = self.buffer[self.front].take();
        self.front = (self.front + 1) % self.buffer.len();
        self.length -= 1;
        value
    }

    /// Doubles the capacity and moves the first element to slot 0.
    fn grow(&mut self) {
        let capacity = self.buffer.len();
        let mut buffer = allocate(2 * capacity);
        for i in 0..self.length {
            buffer[i] = self.buffer[(self.front + i) % capacity].take();
        }
        self.buffer = buffer;
        self.front = 0;
    }
}

//: sections
