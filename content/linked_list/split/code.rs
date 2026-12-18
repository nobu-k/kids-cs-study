impl<T> LinkedList<T> {
    /// Removes the second half of the elements and returns it as a list. If the
    /// length is odd, this list keeps one element more than the other.
    pub fn split(&mut self) -> LinkedList<T> {
        //: begin
        let half = self.len().div_ceil(2);
        let mut link = &mut self.head;
        for _ in 0..half {
            link = &mut link.as_mut().unwrap().next;
        }
        LinkedList { head: link.take() }
        //: end
    }
}
