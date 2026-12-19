impl Cache {
    /// Stores `value` for `key`. If the cache is full, another entry is forgotten.
    pub fn put(&mut self, key: &str, value: i64) {
        //: begin
        let Some(&index) = self.indexes.get(key) else {
            self.add(key, value);
            return;
        };
        self.entries[index].value = value;
        self.unlink(index);
        self.link_first(index);
        //: end
    }
}
