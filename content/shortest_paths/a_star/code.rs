impl Graph {
    /// Returns the length of the shortest way from `start` to `goal`, or `None`,
    /// and the visited nodes. `estimates` has for each node a number that is not
    /// greater than its distance from the goal. No weight may be negative.
    pub fn a_star(
        &self,
        start: usize,
        goal: usize,
        estimates: &[i64],
    ) -> (Option<i64>, Vec<usize>) {
        //: bug
        // TODO: this is `distance_to`. Use the estimates in the heap.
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
            if node == goal {
                return (distances[goal], visited);
            }
            for edge in &self.edges[node] {
                if Self::relax(&mut distances, node, edge)
                    && let Some(distance) = distances[edge.target]
                {
                    heap.push((distance, edge.target));
                }
            }
        }
        (None, visited)
        //: begin
        let mut distances = vec![None; self.len()];
        distances[start] = Some(0);
        let mut visited = Vec::new();
        let mut is_visited = vec![false; self.len()];
        let mut heap = MinHeap::new();
        heap.push((estimates[start], start));
        while let Some((_, node)) = heap.pop() {
            if is_visited[node] {
                continue;
            }
            is_visited[node] = true;
            visited.push(node);
            if node == goal {
                return (distances[goal], visited);
            }
            for edge in &self.edges[node] {
                if Self::relax(&mut distances, node, edge)
                    && let Some(distance) = distances[edge.target]
                {
                    heap.push((distance + estimates[edge.target], edge.target));
                }
            }
        }
        (None, visited)
        //: end
    }
}
