impl<T> Vector<T> {
    /// Doubles the capacity and keeps the elements.
    fn grow(&mut self) {
        //: begin
        let mut buffer = allocate(2 * self.buffer.len());
        for i in 0..self.length {
            buffer[i] = self.buffer[i].take();
        }
        self.buffer = buffer;
        //: end
    }
}
