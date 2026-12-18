impl Graph {
    /// Returns the length of the shortest way from `start` to each node. It is
    /// `None` for nodes that cannot be reached. Weights may be negative, but there
    /// must not be a cycle with a negative length.
    pub fn bellman_ford(&self, start: usize) -> Vec<Option<i64>> {
        //: begin
        let mut distances = vec![None; self.len()];
        distances[start] = Some(0);
        for _ in 1..self.len() {
            for source in 0..self.len() {
                for edge in &self.edges[source] {
                    Self::relax(&mut distances, source, edge);
                }
            }
        }
        distances
        //: end
    }
}
