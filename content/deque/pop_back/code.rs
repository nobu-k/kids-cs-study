impl<T> Deque<T> {
    /// Removes the last element and returns it. Returns `None` if the deque is
    /// empty.
    pub fn pop_back(&mut self) -> Option<T> {
        //: begin
        if self.length == 0 {
            return None;
        }
        self.length -= 1;
        let slot = (self.front + self.length) % self.buffer.len();
        self.buffer[slot].take()
        //: end
    }
}
