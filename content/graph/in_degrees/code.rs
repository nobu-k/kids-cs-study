impl Graph {
    /// Returns the number of edges that lead to each node.
    pub fn in_degrees(&self) -> Vec<usize> {
        //: begin
        let mut result = vec![0; self.len()];
        for targets in &self.neighbors {
            for &target in targets {
                result[target] += 1;
            }
        }
        result
        //: end
    }
}
