impl<T: Ord> MinHeap<T> {
    /// Returns all elements in ascending order.
    pub fn into_sorted(mut self) -> Vec<T> {
        //: begin
        let mut result = Vec::new();
        while let Some(smallest) = self.pop() {
            result.push(smallest);
        }
        result
        //: end
    }
}
