impl<T> Vector<T> {
    /// Removes the element at `index` and returns it. The last element takes its
    /// place.
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> T {
        self.check_index(index);
        //: begin
        let removed = self.buffer[index].take();
        self.length -= 1;
        self.buffer[index] = self.buffer[self.length].take();
        removed.unwrap()
        //: end
    }
}
