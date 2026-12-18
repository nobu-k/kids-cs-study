//: include ../shared/buffer.rs

//: baseline Fields buffer and length, Vector::new(), v.len(), v[i]
use std::ops::{Index, IndexMut};

/// A variable-length array.
pub struct Vector<T> {
    /// The elements are in the first `length` slots. The other slots are empty.
    buffer: Buffer<T>,
    length: usize,
}

impl<T> Vector<T> {
    /// Creates an empty vector, with room for 4 elements.
    pub fn new() -> Self {
        Vector {
            buffer: allocate(4),
            length: 0,
        }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.length
    }

    /// Panics unless there is an element at `index`.
    #[track_caller]
    fn check_index(&self, index: usize) {
        if index >= self.length {
            panic!("there is no element {index}: the length is {}", self.length);
        }
    }
}

/// `v[index]`: the element at `index`.
impl<T> Index<usize> for Vector<T> {
    type Output = T;

    #[track_caller]
    fn index(&self, index: usize) -> &T {
        self.check_index(index);
        self.buffer[index].as_ref().expect("the slot is empty")
    }
}

/// `v[index] = value`: replaces the element at `index`.
impl<T> IndexMut<usize> for Vector<T> {
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut T {
        self.check_index(index);
        self.buffer[index].as_mut().expect("the slot is empty")
    }
}

//: sections
