impl Graph {
    /// Divides the nodes into two groups, so that no neighbors are in the same
    /// one. Returns the group of each node, 0 or 1, or `None` if it is impossible.
    /// Every edge must lead in both directions.
    pub fn two_groups(&self) -> Option<Vec<usize>> {
        //: begin
        let mut groups = vec![None; self.len()];
        for start in 0..self.len() {
            if groups[start].is_some() {
                continue;
            }
            groups[start] = Some(0);
            let mut queue = VecDeque::from([(start, 0)]);
            while let Some((node, group)) = queue.pop_front() {
                for &neighbor in &self.neighbors[node] {
                    if groups[neighbor] == Some(group) {
                        return None;
                    }
                    if groups[neighbor].is_none() {
                        groups[neighbor] = Some(1 - group);
                        queue.push_back((neighbor, 1 - group));
                    }
                }
            }
        }
        groups.into_iter().collect()
        //: end
    }
}
