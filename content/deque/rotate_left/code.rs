impl<T> Deque<T> {
    /// Moves the first `count` elements to the back, one after the other.
    pub fn rotate_left(&mut self, count: usize) {
        //: begin
        for _ in 0..count {
            if let Some(value) = self.pop_front() {
                self.push_back(value);
            }
        }
        //: end
    }
}
