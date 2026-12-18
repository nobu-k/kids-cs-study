impl Graph {
    /// Returns a new graph in which all edges lead in the opposite direction.
    pub fn reversed(&self) -> Graph {
        //: begin
        let mut result = Graph::new(self.len());
        for source in 0..self.len() {
            for &target in &self.neighbors[source] {
                result.add_edge(target, source);
            }
        }
        result
        //: end
    }
}
