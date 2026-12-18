impl<T> Queue<T> {
    /// Removes the element at the front and returns it. Returns `None` if the
    /// queue is empty.
    pub fn dequeue(&mut self) -> Option<T> {
        //: begin
        if self.length == 0 {
            return None;
        }
        let value = self.buffer[self.front].take();
        self.front = (self.front + 1) % self.buffer.len();
        self.length -= 1;
        value
        //: end
    }
}
