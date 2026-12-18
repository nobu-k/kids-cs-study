impl<T: PartialEq> Vector<T> {
    /// Keeps only the first of neighbouring equal elements.
    pub fn dedup(&mut self) {
        //: begin
        let mut kept = 0;
        for i in 0..self.length {
            if kept == 0 || self[i] != self[kept - 1] {
                self.swap(kept, i);
                kept += 1;
            }
        }
        self.truncate(kept);
        //: end
    }
}
