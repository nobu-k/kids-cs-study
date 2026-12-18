impl<T> Queue<T> {
    /// Returns the element at the front without removing it, or `None` if the
    /// queue is empty.
    pub fn peek(&self) -> Option<&T> {
        //: begin
        self.buffer[self.front].as_ref()
        //: end
    }
}
