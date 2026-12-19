impl Graph {
    /// Returns all nodes that can be reached from `start`, the nearest ones first.
    pub fn breadth_first(&self, start: usize) -> Vec<usize> {
        let mut found = vec![false; self.len()];
        found[start] = true;
        let mut order: Vec<usize> = Vec::new();
        let mut queue = VecDeque::from([start]);
        //: begin
        while let Some(node) = queue.pop_front() {
            order.push(node);
            for &neighbor in &self.neighbors[node] {
                if !found[neighbor] {
                    found[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }
        order
        //: end
    }
}
