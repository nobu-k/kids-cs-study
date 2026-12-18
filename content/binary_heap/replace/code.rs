impl<T: Ord> MinHeap<T> {
    /// Removes the smallest element, adds `value` and returns the removed one.
    /// Panics if the heap is empty.
    pub fn replace(&mut self, value: T) -> T {
        //: begin
        let smallest = std::mem::replace(&mut self.items[0], value);
        self.sift_down(0);
        smallest
        //: end
    }
}
