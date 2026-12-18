impl<V> HashMap<V> {
    /// Returns the value that belongs to `key`, or `None` if there is none.
    pub fn get(&self, key: &str) -> Option<&V> {
        //: begin
        for entry in &self.buckets[self.bucket_index(key)] {
            if entry.key == key {
                return Some(&entry.value);
            }
        }
        None
        //: end
    }
}
