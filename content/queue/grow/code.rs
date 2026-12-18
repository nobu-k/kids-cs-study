impl<T> Queue<T> {
    /// Doubles the capacity and moves the first element to slot 0.
    fn grow(&mut self) {
        //: begin
        let capacity = self.buffer.len();
        let mut buffer = allocate(2 * capacity);
        for i in 0..self.length {
            buffer[i] = self.buffer[(self.front + i) % capacity].take();
        }
        self.buffer = buffer;
        self.front = 0;
        //: end
    }
}
