impl<T: Ord> MinHeap<T> {
    /// Removes the smallest element and returns it. Returns `None` if the heap is
    /// empty.
    pub fn pop(&mut self) -> Option<T> {
        //: begin
        if self.items.is_empty() {
            return None;
        }
        let smallest = self.items.swap_remove(0);
        self.sift_down(0);
        Some(smallest)
        //: end
    }
}
