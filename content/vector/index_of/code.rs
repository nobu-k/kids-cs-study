impl<T: PartialEq> Vector<T> {
    /// Returns the index of the first element equal to `value`, or `None`.
    pub fn index_of(&self, value: &T) -> Option<usize> {
        //: begin
        for i in 0..self.length {
            if self[i] == *value {
                return Some(i);
            }
        }
        None
        //: end
    }
}
