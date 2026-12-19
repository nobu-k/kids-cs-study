impl Cache {
    /// Removes the least recently used entry, and returns its index, which is free now.
    fn drop_oldest(&mut self) -> usize {
        //: begin
        let oldest = self.entries[ENDS].previous;
        self.unlink(oldest);
        self.indexes.remove(&self.entries[oldest].key);
        oldest
        //: end
    }
}
