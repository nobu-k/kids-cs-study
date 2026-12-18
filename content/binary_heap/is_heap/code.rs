impl<T: Ord> MinHeap<T> {
    /// Returns whether no element is smaller than its parent.
    fn is_heap(&self) -> bool {
        //: begin
        for i in 1..self.items.len() {
            if self.items[i] < self.items[(i - 1) / 2] {
                return false;
            }
        }
        true
        //: end
    }
}
