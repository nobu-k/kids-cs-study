impl<T> LinkedList<T> {
    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        //: begin
        let mut count = 0;
        let mut link = &self.head;
        while let Some(node) = link {
            count += 1;
            link = &node.next;
        }
        count
        //: end
    }
}
