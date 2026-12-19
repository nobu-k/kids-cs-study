impl<T> LinkedList<T> {
    /// Returns the link to the node at `position`. The link at the end of the list is
    /// `None`. Panics if `position` is greater than the length.
    fn link_at(&mut self, position: usize) -> &mut Link<T> {
        //: begin
        let mut link = &mut self.head;
        for _ in 0..position {
            let node = link.as_mut().expect("the list is too short");
            link = &mut node.next;
        }
        link
        //: end
    }
}
