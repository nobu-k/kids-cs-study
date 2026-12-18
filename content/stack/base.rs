//: include ../shared/settings.rs

//: baseline Stack: Stack::new(), push(value), pop(), peek(), len()
/// A stack: the element that was added last is the first to leave.
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Puts `value` on top.
    pub fn push(&mut self, value: T) {
        self.items.push(value);
    }

    /// Removes the element on top and returns it, or `None` if there is none.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Returns the element on top, or `None` if there is none.
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }
}

//: sections
