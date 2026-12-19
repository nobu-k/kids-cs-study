impl Cache {
    /// Takes the entry at `index` out of the list.
    fn unlink(&mut self, index: usize) {
        //: begin
        let Entry { previous, next, .. } = self.entries[index];
        self.entries[previous].next = next;
        self.entries[next].previous = previous;
        //: end
    }
}
