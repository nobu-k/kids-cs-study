impl Graph {
    /// Adds edges between `a` and `b` in both directions.
    pub fn connect(&mut self, a: usize, b: usize) {
        //: begin
        self.add_edge(a, b);
        self.add_edge(b, a);
        //: end
    }
}
