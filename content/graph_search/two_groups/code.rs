impl Graph {
    /// Divides the nodes into two groups, so that no neighbors are in the same
    /// one. Returns the group of each node, 0 or 1, or `None` if it is impossible.
    /// Every edge must lead in both directions.
    pub fn two_groups(&self) -> Option<Vec<usize>> {
        //: begin
        let mut groups = vec![None; self.len()];
        for start in 0..self.len() {
            if groups[start].is_none() && !self.fill_groups(start, &mut groups) {
                return None;
            }
        }
        // All of them are `Some` now.
        groups.into_iter().collect()
        //: end
    }
}
