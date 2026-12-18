impl<T> LinkedList<T> {
    /// Adds `value` before the first element.
    pub fn push_front(&mut self, value: T) {
        //: begin
        let next = self.head.take();
        self.head = Some(Box::new(Node { value, next }));
        //: end
    }
}
