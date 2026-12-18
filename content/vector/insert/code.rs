impl<T> Vector<T> {
    /// Inserts `value` so that it becomes the element at `index`. The elements
    /// from `index` on move one position to the right.
    #[track_caller]
    pub fn insert(&mut self, index: usize, value: T) {
        if index > self.length {
            panic!("cannot insert at {index}: the length is {}", self.length);
        }
        //: begin
        if self.length == self.buffer.len() {
            self.grow();
        }
        for i in (index..self.length).rev() {
            self.buffer[i + 1] = self.buffer[i].take();
        }
        self.buffer[index] = Some(value);
        self.length += 1;
        //: end
    }
}
