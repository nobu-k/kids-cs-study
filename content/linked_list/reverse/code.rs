impl<T> LinkedList<T> {
    /// Reverses the order of the elements.
    pub fn reverse(&mut self) {
        //: begin
        let mut reversed = None;
        let mut rest = self.head.take();
        while let Some(mut node) = rest {
            rest = node.next;
            node.next = reversed;
            reversed = Some(node);
        }
        self.head = reversed;
        //: end
    }
}
