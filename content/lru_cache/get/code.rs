impl Cache {
    /// Returns the value for `key`, or `None` if it is not in the cache.
    pub fn get(&mut self, key: &str) -> Option<i64> {
        //: begin
        let index = *self.indexes.get(key)?;
        self.unlink(index);
        self.link_first(index);
        Some(self.entries[index].value)
        //: end
    }
}
