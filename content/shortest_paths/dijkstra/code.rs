impl Graph {
    /// Returns the length of the shortest way from `start` to each node. It is
    /// `None` for nodes that cannot be reached. No weight may be negative.
    pub fn dijkstra(&self, start: usize) -> Vec<Option<i64>> {
        //: begin
        let mut distances = vec![None; self.len()];
        distances[start] = Some(0);
        let mut heap = MinHeap::new();
        heap.push((0, start));
        while let Some((distance, node)) = heap.pop() {
            if Some(distance) > distances[node] {
                continue;
            }
            for edge in &self.edges[node] {
                if Self::relax(&mut distances, node, edge) {
                    heap.push((distance + edge.weight, edge.target));
                }
            }
        }
        distances
        //: end
    }
}
