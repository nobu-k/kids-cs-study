impl<V> HashMap<V> {
    /// Stores `value` for `key`. Replaces the old value if there is one.
    pub fn insert(&mut self, key: &str, value: V) {
        //: begin
        let index = self.bucket_index(key);
        for entry in &mut self.buckets[index] {
            if entry.key == key {
                entry.value = value;
                return;
            }
        }
        if self.length == self.buckets.len() {
            self.grow();
        }
        let index = self.bucket_index(key);
        self.buckets[index].push(Entry {
            key: key.to_string(),
            value,
        });
        self.length += 1;
        //: end
    }
}
