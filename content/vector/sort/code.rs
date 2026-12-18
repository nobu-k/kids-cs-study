impl<T: Ord> Vector<T> {
    /// Sorts the elements in ascending order.
    pub fn sort(&mut self) {
        self.sort_range(0, self.length);
    }

    /// Sorts the elements from `low` up to, but not including, `high`.
    fn sort_range(&mut self, low: usize, high: usize) {
        //: begin
        if high - low < 2 {
            return;
        }
        let middle = self.partition(low, high);
        self.sort_range(low, middle);
        self.sort_range(middle + 1, high);
        //: end
    }
}
