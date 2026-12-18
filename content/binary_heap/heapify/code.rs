impl<T: Ord> MinHeap<T> {
    /// Creates a heap with the given elements, in any order.
    pub fn from_vec(items: Vec<T>) -> Self {
        let mut heap = MinHeap { items };
        heap.heapify();
        heap
    }

    /// Puts the elements, which can be in any order, into the order of a heap.
    fn heapify(&mut self) {
        //: begin
        for position in (0..self.items.len() / 2).rev() {
            self.sift_down(position);
        }
        //: end
    }
}
