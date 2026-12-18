impl<T> LinkedList<T> {
    /// Returns the element at `position`, or `None` if there is no such element.
    /// The first element has the position 0.
    pub fn get(&self, position: usize) -> Option<&T> {
        //: begin
        let mut link = &self.head;
        for _ in 0..position {
            link = &link.as_ref()?.next;
        }
        link.as_ref().map(|node| &node.value)
        //: end
    }
}
