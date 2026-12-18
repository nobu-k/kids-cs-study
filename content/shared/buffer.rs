//: provided Buffer: a fixed number of slots, the only storage to use
// Exercises are incomplete at first, and no section uses all methods.
#![allow(unused)]

/// A fixed number of slots in memory. A slot is `Some(element)` or empty: `None`.
type Buffer<T> = Box<[Option<T>]>;

/// Creates a buffer with `size` empty slots.
fn allocate<T>(size: usize) -> Buffer<T> {
    (0..size).map(|_| None).collect()
}
