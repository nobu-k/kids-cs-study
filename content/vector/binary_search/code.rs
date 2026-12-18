impl<T: Ord> Vector<T> {
    /// Returns the index of an element equal to `value`, or `None`. The elements
    /// must be in ascending order.
    pub fn binary_search(&self, value: &T) -> Option<usize> {
        //: begin
        let mut low = 0;
        let mut high = self.length;
        while low < high {
            let middle = (low + high) / 2;
            if self[middle] < *value {
                low = middle + 1;
            } else if self[middle] > *value {
                high = middle;
            } else {
                return Some(middle);
            }
        }
        None
        //: end
    }
}
