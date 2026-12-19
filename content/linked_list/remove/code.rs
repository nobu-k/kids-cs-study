impl<T> LinkedList<T> {
    /// Removes the element at `position` and returns it. Panics if there is no
    /// such element.
    pub fn remove(&mut self, position: usize) -> T {
        //: begin
        let link = self.link_at(position);
        let node = link.take().expect("the list is too short");
        *link = node.next;
        node.value
        //: end
    }
}
