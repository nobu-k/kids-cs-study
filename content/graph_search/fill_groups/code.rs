impl Graph {
    /// Puts `start` into group 0, and all nodes that it can reach into the right group.
    /// Returns false if two neighbors end up in the same group, and true otherwise.
    fn fill_groups(&self, start: usize, groups: &mut [Option<usize>]) -> bool {
        groups[start] = Some(0);
        let mut queue = VecDeque::from([(start, 0)]);
        //: begin
        while let Some((node, group)) = queue.pop_front() {
            for &neighbor in &self.neighbors[node] {
                if groups[neighbor].is_none() {
                    groups[neighbor] = Some(1 - group);
                    queue.push_back((neighbor, 1 - group));
                } else if groups[neighbor] == Some(group) {
                    return false;
                }
            }
        }
        true
        //: end
    }
}
