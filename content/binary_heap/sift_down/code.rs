impl<T: Ord> MinHeap<T> {
    /// Swaps the element at `position` with its smaller child while that is
    /// smaller.
    fn sift_down(&mut self, mut position: usize) {
        //: begin
        let items = &mut self.items;
        while 2 * position + 1 < items.len() {
            let mut child = 2 * position + 1;
            if child + 1 < items.len() && items[child + 1] < items[child] {
                child += 1;
            }
            if items[position] <= items[child] {
                return;
            }
            items.swap(position, child);
            position = child;
        }
        //: end
    }
}
