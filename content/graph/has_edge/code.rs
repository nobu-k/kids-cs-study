impl Graph {
    /// Returns whether an edge leads from `source` to `target`.
    pub fn has_edge(&self, source: usize, target: usize) -> bool {
        //: begin
        self.neighbors[source].contains(&target)
        //: end
    }
}
