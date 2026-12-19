impl<T> LinkedList<T> {
    /// Inserts `value` so that it is at `position` afterwards. Panics if
    /// `position` is greater than the length.
    pub fn insert(&mut self, position: usize, value: T) {
        //: begin
        let link = self.link_at(position);
        let next = link.take();
        *link = Some(Box::new(Node { value, next }));
        //: end
    }
}
