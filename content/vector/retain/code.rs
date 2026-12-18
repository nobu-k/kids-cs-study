impl<T> Vector<T> {
    /// Removes all elements for which `keep(&element)` is false. The other
    /// elements stay in order.
    pub fn retain(&mut self, keep: impl Fn(&T) -> bool) {
        //: begin
        let mut kept = 0;
        for i in 0..self.length {
            if keep(&self[i]) {
                self.swap(kept, i);
                kept += 1;
            }
        }
        self.truncate(kept);
        //: end
    }
}
