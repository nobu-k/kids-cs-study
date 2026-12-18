impl<T> Vector<T> {
    /// Reverses the order of the elements.
    pub fn reverse(&mut self) {
        //: begin
        for i in 0..self.length / 2 {
            self.swap(i, self.length - 1 - i);
        }
        //: end
    }
}
