impl<V> HashMap<V> {
    /// Doubles the number of buckets.
    fn grow(&mut self) {
        //: begin
        let new_buckets = empty_buckets(2 * self.buckets.len());
        let old_buckets = std::mem::replace(&mut self.buckets, new_buckets);
        for entry in old_buckets.into_iter().flatten() {
            let index = self.bucket_index(&entry.key);
            self.buckets[index].push(entry);
        }
        //: end
    }
}
