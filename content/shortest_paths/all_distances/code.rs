impl Graph {
    /// Returns a table: `table[a][b]` is the length of the shortest way from a to b.
    /// It is `None` if there is no way. Weights may be negative, but there must not
    /// be a cycle with a negative length.
    pub fn all_distances(&self) -> Vec<Vec<Option<i64>>> {
        let mut table = vec![vec![None; self.len()]; self.len()];
        for source in 0..self.len() {
            for edge in &self.edges[source] {
                table[source][edge.target] = Some(edge.weight);
            }
            table[source][source] = Some(0);
        }
        self.allow_stopovers(&mut table);
        table
    }

    /// Improves the entries of `table` with ways that lead through other nodes.
    fn allow_stopovers(&self, table: &mut [Vec<Option<i64>>]) {
        //: begin
        for stopover in 0..self.len() {
            for a in 0..self.len() {
                for b in 0..self.len() {
                    if let (Some(first), Some(second)) = (table[a][stopover], table[stopover][b])
                        && table[a][b].is_none_or(|best| first + second < best)
                    {
                        table[a][b] = Some(first + second);
                    }
                }
            }
        }
        //: end
    }
}
