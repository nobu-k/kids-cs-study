impl<T> Vector<T> {
    /// Removes the last element and returns it. Returns `None` if the vector is
    /// empty.
    pub fn pop(&mut self) -> Option<T> {
        //: begin
        if self.length == 0 {
            return None;
        }
        self.length -= 1;
        self.buffer[self.length].take()
        //: end
    }
}
