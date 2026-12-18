impl Graph {
    /// Returns the number of the connected component of each node. Every edge must
    /// lead in both directions.
    pub fn components(&self) -> Vec<usize> {
        //: begin
        let mut result = vec![0; self.len()];
        let mut visited = vec![false; self.len()];
        let mut count = 0;
        for start in 0..self.len() {
            if !visited[start] {
                let mut nodes = Vec::new();
                self.visit(start, &mut visited, &mut nodes);
                for node in nodes {
                    result[node] = count;
                }
                count += 1;
            }
        }
        result
        //: end
    }
}
