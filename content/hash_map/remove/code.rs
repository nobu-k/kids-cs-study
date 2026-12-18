impl<V> HashMap<V> {
    /// Removes the entry of `key` and returns its value, or `None` if there is no
    /// such entry.
    pub fn remove(&mut self, key: &str) -> Option<V> {
        //: begin
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        for i in 0..bucket.len() {
            if bucket[i].key == key {
                self.length -= 1;
                return Some(bucket.swap_remove(i).value);
            }
        }
        None
        //: end
    }
}
