impl<T> Vector<T> {
    /// Adds all `values` after the last element, in order.
    pub fn extend(&mut self, values: impl IntoIterator<Item = T>) {
        //: begin
        for value in values {
            self.push(value);
        }
        //: end
    }
}
