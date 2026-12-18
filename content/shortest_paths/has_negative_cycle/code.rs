impl Graph {
    /// Returns whether a cycle with a negative length can be reached from `start`.
    pub fn has_negative_cycle(&self, start: usize) -> bool {
        //: begin
        let mut distances = self.bellman_ford(start);
        for source in 0..self.len() {
            for edge in &self.edges[source] {
                if Self::relax(&mut distances, source, edge) {
                    return true;
                }
            }
        }
        false
        //: end
    }
}
