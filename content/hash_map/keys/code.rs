impl<V> HashMap<V> {
    /// Returns all keys, in no particular order.
    pub fn keys(&self) -> Vec<&str> {
        //: begin
        let mut result = Vec::new();
        for bucket in &self.buckets {
            for entry in bucket {
                result.push(entry.key.as_str());
            }
        }
        result
        //: end
    }
}
