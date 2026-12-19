impl Cache {
    /// Stores `value` for `key`. If the cache is full, another entry is forgotten.
    pub fn put(&mut self, key: &str, value: i64) {
        //: begin
        if let Some(&index) = self.indexes.get(key) {
            self.entries[index].value = value;
            self.unlink(index);
            self.link_first(index);
            return;
        }
        let entry = Entry {
            key: key.to_owned(),
            value,
            previous: ENDS,
            next: ENDS,
        };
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
