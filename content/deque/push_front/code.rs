impl<T> Deque<T> {
    /// Adds `value` before the first element.
    pub fn push_front(&mut self, value: T) {
        //: begin
        if self.length == self.buffer.len() {
            self.grow();
        }
        let capacity = self.buffer.len();
        self.front = (self.front + capacity - 1) % capacity;
        self.buffer[self.front] = Some(value);
        self.length += 1;
        //: end
    }
}
