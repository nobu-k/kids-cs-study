impl<T: Ord> LinkedList<T> {
    /// Moves the elements of `other` into this list. Both lists must be sorted,
    /// and the result is sorted, too. If two elements are equal, the one from
    /// this list goes first.
    pub fn merge(&mut self, other: LinkedList<T>) {
        let mut a = self.head.take();
        let mut b = other.head;
        // The link at the end of the result.
        let mut last = &mut self.head;
        //: begin
        while let (Some(x), Some(y)) = (&a, &b) {
            let smaller = if y.value < x.value { &mut b } else { &mut a };
            let mut node = smaller.take().unwrap();
            *smaller = node.next.take();
            last = &mut last.insert(node).next;
        }
        *last = a.or(b);
        //: end
    }
}
