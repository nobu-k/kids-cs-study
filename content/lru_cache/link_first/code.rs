impl Cache {
    /// Inserts the entry at `index` at the beginning of the list.
    fn link_first(&mut self, index: usize) {
        //: begin
        let first = self.entries[ENDS].next;
        self.entries[index].previous = ENDS;
        self.entries[index].next = first;
        self.entries[first].previous = index;
        self.entries[ENDS].next = index;
        //: end
    }
}
