impl<T: Ord> Vector<T> {
    /// Rearranges the elements from `low` up to, but not including, `high`. The
    /// last of them is the pivot. Elements smaller than the pivot go to its left,
    /// the others to its right. Returns the new index of the pivot.
    fn partition(&mut self, low: usize, high: usize) -> usize {
        //: begin
        let pivot = high - 1;
        let mut boundary = low;
        for i in low..pivot {
            if self[i] < self[pivot] {
                self.swap(i, boundary);
                boundary += 1;
            }
        }
        self.swap(boundary, pivot);
        boundary
        //: end
    }
}
