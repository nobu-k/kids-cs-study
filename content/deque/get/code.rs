impl<T> Deque<T> {
    /// Returns the element at `position`, or `None` if there is no such element.
    /// The first element has the position 0.
    pub fn get(&self, position: usize) -> Option<&T> {
        if position >= self.length {
            return None;
        }
        self.buffer[self.slot(position)].as_ref()
    }

    /// Returns the slot of the element at `position`.
    fn slot(&self, position: usize) -> usize {
        //: begin
        (self.front + position) % self.buffer.len()
        //: end
    }
}
