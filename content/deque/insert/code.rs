impl<T> Deque<T> {
    /// Inserts `value` so that it is at `position` afterwards. Moves the elements
    /// before or behind it, whichever are fewer. Panics if `position` is greater
    /// than `len()`.
    pub fn insert(&mut self, position: usize, value: T) {
        assert!(position <= self.length, "cannot insert at {position}");
        //: begin
        if position < self.length - position {
            self.push_front(value);
            for i in 0..position {
                self.swap(i, i + 1);
            }
        } else {
            self.push_back(value);
            for i in (position + 1..self.length).rev() {
                self.swap(i, i - 1);
            }
        }
        //: end
    }

    /// Swaps the elements at the positions `i` and `j`.
    fn swap(&mut self, i: usize, j: usize) {
        let (a, b) = (self.slot(i), self.slot(j));
        self.buffer.swap(a, b);
    }
}
