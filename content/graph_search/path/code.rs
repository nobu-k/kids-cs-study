impl Graph {
    /// Returns the nodes on a shortest way from `start` to `goal`, or `None` if
    /// there is no way.
    pub fn path(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        let previous = self.previous_nodes(start);
        //: begin
        let mut node = goal;
        let mut result = vec![goal];
        while node != start {
            node = previous[node]?;
            result.push(node);
        }
        result.reverse();
        Some(result)
        //: end
    }

    /// Returns for each node the one before it on a shortest way from `start`. It
    /// is `None` for `start` and for nodes that cannot be reached.
    fn previous_nodes(&self, start: usize) -> Vec<Option<usize>> {
        let mut previous = vec![None; self.len()];
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            for &neighbor in &self.neighbors[node] {
                if neighbor != start && previous[neighbor].is_none() {
                    previous[neighbor] = Some(node);
                    queue.push_back(neighbor);
                }
            }
        }
        previous
    }
}
