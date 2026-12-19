impl Cache {
    /// Adds an entry for a new key. If the cache is full, another entry is forgotten.
    fn add(&mut self, key: &str, value: i64) {
        let entry = Entry {
            key: key.to_owned(),
            value,
            previous: ENDS,
            next: ENDS,
        };
        //: begin
        let index = if self.indexes.len() == self.capacity {
            let free = self.drop_oldest();
            self.entries[free] = entry;
            free
        } else {
            self.entries.push(entry);
            self.entries.len() - 1
        };
        self.indexes.insert(key.to_owned(), index);
        self.link_first(index);
        //: end
    }
}
