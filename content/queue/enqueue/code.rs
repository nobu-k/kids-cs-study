impl<T> Queue<T> {
    /// Adds `value` at the back.
    pub fn enqueue(&mut self, value: T) {
        //: begin
        if self.length == self.buffer.len() {
            self.grow();
        }
        let slot = (self.front + self.length) % self.buffer.len();
        self.buffer[slot] = Some(value);
        self.length += 1;
        //: end
    }
}
