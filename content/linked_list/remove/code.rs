impl<T> LinkedList<T> {
    /// Removes the element at `position` and returns it. Panics if there is no
    /// such element.
    pub fn remove(&mut self, position: usize) -> T {
        //: begin
        let mut link = &mut self.head;
        for _ in 0..position {
            let node = link.as_mut().expect("the list is too short");
            link = &mut node.next;
        }
        let node = link.take().expect("the list is too short");
        *link = node.next;
        node.value
        //: end
    }
}
