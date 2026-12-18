impl<T: Ord> Vector<T> {
    /// Sorts the elements in ascending order.
    pub fn insertion_sort(&mut self) {
        //: begin
        for i in 1..self.length {
            let mut j = i;
            while j > 0 && self[j] < self[j - 1] {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
        //: end
    }
}
