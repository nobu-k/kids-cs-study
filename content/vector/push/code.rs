impl<T> Vector<T> {
    /// Adds `value` after the last element.
    pub fn push(&mut self, value: T) {
        //: begin
        if self.length == self.buffer.len() {
            self.grow();
        }
        self.buffer[self.length] = Some(value);
        self.length += 1;
        //: end
    }
}
