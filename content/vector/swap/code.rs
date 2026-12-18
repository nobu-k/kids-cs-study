impl<T> Vector<T> {
    /// Exchanges the elements at the indices `i` and `j`.
    #[track_caller]
    pub fn swap(&mut self, i: usize, j: usize) {
        self.check_index(i);
        self.check_index(j);
        //: begin
        let first = self.buffer[i].take();
        self.buffer[i] = self.buffer[j].take();
        self.buffer[j] = first;
        //: end
    }
}
