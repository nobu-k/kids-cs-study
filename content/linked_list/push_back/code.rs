impl<T> LinkedList<T> {
    /// Adds `value` after the last element.
    pub fn push_back(&mut self, value: T) {
        //: begin
        let mut link = &mut self.head;
        while let Some(node) = link {
            link = &mut node.next;
        }
        *link = Some(Box::new(Node { value, next: None }));
        //: end
    }
}
