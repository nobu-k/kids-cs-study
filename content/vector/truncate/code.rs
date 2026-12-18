impl<T> Vector<T> {
    /// Keeps the first `length` elements and drops the others. Does nothing if
    /// the vector is not longer than `length`.
    pub fn truncate(&mut self, length: usize) {
        //: begin
        while self.length > length {
            self.length -= 1;
            self.buffer[self.length] = None;
        }
        //: end
    }
}
