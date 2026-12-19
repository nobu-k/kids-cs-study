impl Graph {
    /// Returns the length of the shortest way from `start` to `goal`, or `None`,
    /// and the visited nodes. No weight may be negative.
    pub fn distance_to(&self, start: usize, goal: usize) -> (Option<i64>, Vec<usize>) {
        let mut distances = vec![None; self.len()];
        distances[start] = Some(0);
        let mut visited = Vec::new();
        let mut is_visited = vec![false; self.len()];
        let mut heap = MinHeap::new();
        heap.push((0, start));
        while let Some((_, node)) = heap.pop() {
            if is_visited[node] {
                continue;
            }
            is_visited[node] = true;
            visited.push(node);
            //: bug
            // TODO: stop if this is the goal
            //: begin
            if node == goal {
                return (distances[goal], visited);
            }
            //: end
            for edge in &self.edges[node] {
                if Self::relax(&mut distances, node, edge)
                    && let Some(distance) = distances[edge.target]
                {
                    heap.push((distance, edge.target));
                }
            }
        }
        (None, visited)
    }
}
