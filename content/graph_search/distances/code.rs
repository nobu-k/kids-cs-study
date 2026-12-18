impl Graph {
    /// Returns the number of steps from `start` to each node. It is `None` for
    /// nodes that cannot be reached.
    pub fn distances(&self, start: usize) -> Vec<Option<usize>> {
        //: begin
        let mut result = vec![None; self.len()];
        result[start] = Some(0);
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((node, distance)) = queue.pop_front() {
            for &neighbor in &self.neighbors[node] {
                if result[neighbor].is_none() {
                    result[neighbor] = Some(distance + 1);
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }
        result
        //: end
    }
}
