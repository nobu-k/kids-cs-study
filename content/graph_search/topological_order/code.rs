impl Graph {
    /// Returns all nodes in an order in which every edge leads forward. Returns
    /// `None` if there is no such order, because the graph has a cycle.
    pub fn topological_order(&self) -> Option<Vec<usize>> {
        let mut waiting_for = self.in_degrees();
        //: begin
        let mut ready: VecDeque<usize> = (0..self.len())
            .filter(|&node| waiting_for[node] == 0)
            .collect();
        let mut order = Vec::new();
        while let Some(node) = ready.pop_front() {
            order.push(node);
            for &neighbor in &self.neighbors[node] {
                waiting_for[neighbor] -= 1;
                if waiting_for[neighbor] == 0 {
                    ready.push_back(neighbor);
                }
            }
        }
        (order.len() == self.len()).then_some(order)
        //: end
    }

    /// Returns the number of edges that lead to each node.
    fn in_degrees(&self) -> Vec<usize> {
        let mut result = vec![0; self.len()];
        for &target in self.neighbors.iter().flatten() {
            result[target] += 1;
        }
        result
    }
}
