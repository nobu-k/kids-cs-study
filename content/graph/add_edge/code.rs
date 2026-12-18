impl Graph {
    /// Adds an edge that leads from `source` to `target`.
    pub fn add_edge(&mut self, source: usize, target: usize) {
        //: begin
        self.neighbors[source].push(target);
        //: end
    }
}
