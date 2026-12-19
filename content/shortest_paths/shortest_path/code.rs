impl Graph {
    /// Returns the nodes on the shortest way from `start` to `goal`, or `None` if
    /// there is no way. No weight may be negative.
    pub fn shortest_path(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        let previous = self.previous_nodes(start);
        let mut node = goal;
        let mut path = vec![goal];
        while node != start {
            node = previous[node]?;
            path.push(node);
        }
        path.reverse();
        Some(path)
    }

    /// Returns for each node the one before it on the shortest way from `start`. It
    /// is `None` for `start` and for nodes that cannot be reached.
    fn previous_nodes(&self, start: usize) -> Vec<Option<usize>> {
        //: bug
        // TODO: this is Dijkstra's algorithm. Fill in `previous`, too.
        let mut previous = vec![None; self.len()];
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
        previous
        //: begin
        let mut previous = vec![None; self.len()];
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
                    previous[edge.target] = Some(node);
                    heap.push((distance + edge.weight, edge.target));
                }
            }
        }
        previous
        //: end
    }
}
