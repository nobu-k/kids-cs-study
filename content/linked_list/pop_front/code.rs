impl<T> LinkedList<T> {
    /// Removes the first element and returns it. Returns `None` if the list is
    /// empty.
    pub fn pop_front(&mut self) -> Option<T> {
        //: begin
        let node = self.head.take()?;
        self.head = node.next;
        Some(node.value)
        //: end
    }
}
