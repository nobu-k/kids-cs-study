impl<T: Ord> LinkedList<T> {
    /// Sorts the elements in ascending order.
    pub fn sort(&mut self) {
        //: begin
        if self.len() < 2 {
            return;
        }
        let mut second_half = self.split();
        self.sort();
        second_half.sort();
        self.merge(second_half);
        //: end
    }
}
