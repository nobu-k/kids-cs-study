impl Graph {
    /// Returns a table in which `table[a][b]` says whether an edge leads from a
    /// to b.
    pub fn to_matrix(&self) -> Vec<Vec<bool>> {
        //: begin
        let mut table = vec![vec![false; self.len()]; self.len()];
        for source in 0..self.len() {
            for &target in &self.neighbors[source] {
                table[source][target] = true;
            }
        }
        table
        //: end
    }
}
