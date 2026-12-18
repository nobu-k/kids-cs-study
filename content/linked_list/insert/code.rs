impl<T> LinkedList<T> {
    /// Inserts `value` so that it is at `position` afterwards. Panics if
    /// `position` is greater than the length.
    pub fn insert(&mut self, position: usize, value: T) {
        //: begin
        let mut link = &mut self.head;
        for _ in 0..position {
            let node = link.as_mut().expect("the list is too short");
            link = &mut node.next;
        }
        let next = link.take();
        *link = Some(Box::new(Node { value, next }));
        //: end
    }
}
