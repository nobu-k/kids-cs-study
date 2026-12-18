impl<T> Vector<T> {
    /// Removes the element at `index` and returns it. The elements after it move
    /// one position to the left.
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> T {
        self.check_index(index);
        //: begin
        let removed = self.buffer[index].take();
        for i in index..self.length - 1 {
            self.buffer[i] = self.buffer[i + 1].take();
        }
        self.length -= 1;
        removed.unwrap()
        //: end
    }
}
