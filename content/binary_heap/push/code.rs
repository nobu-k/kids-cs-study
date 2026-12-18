impl<T: Ord> MinHeap<T> {
    /// Adds `value`.
    pub fn push(&mut self, value: T) {
        self.items.push(value);
        self.sift_up(self.items.len() - 1);
    }

    /// Swaps the element at `position` with its parent while it is smaller.
    fn sift_up(&mut self, mut position: usize) {
        //: begin
        while position > 0 {
            let parent = (position - 1) / 2;
            if self.items[parent] <= self.items[position] {
                return;
            }
            self.items.swap(parent, position);
            position = parent;
        }
        //: end
    }
}
