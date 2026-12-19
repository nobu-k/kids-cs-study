impl<V> HashMap<V> {
    /// Stores `value` for `key`. Replaces the old value if there is one.
    pub fn insert(&mut self, key: &str, value: V) {
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        //: bug
        // TODO: replace the value of the key, or add a new entry
        //: begin
        for entry in bucket.iter_mut() {
            if entry.key == key {
                entry.value = value;
                return;
            }
        }
        bucket.push(Entry {
            key: key.to_string(),
            value,
        });
        self.length += 1;
        //: end
        if self.length > self.buckets.len() {
            // The buckets get too long. A later section is about this.
            self.grow();
        }
    }
}
