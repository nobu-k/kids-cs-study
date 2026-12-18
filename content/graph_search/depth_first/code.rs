impl Graph {
    /// Returns all nodes that can be reached from `start`, in the order of the
    /// visits.
    pub fn depth_first(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.len()];
        let mut order = Vec::new();
        self.visit(start, &mut visited, &mut order);
        order
    }

    /// Visits `node` and all nodes that can be reached from it, except visited
    /// ones. Appends each of them to `order`.
    fn visit(&self, node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
        //: begin
        visited[node] = true;
        order.push(node);
        for &neighbor in &self.neighbors[node] {
            if !visited[neighbor] {
                self.visit(neighbor, visited, order);
            }
        }
        //: end
    }
}
