impl Graph {
    /// Returns the sum of the weights along `path`, a list of nodes. Returns
    /// `None` if one of the edges does not exist.
    pub fn path_length(&self, path: &[usize]) -> Option<i64> {
        //: begin
        let mut length = 0;
        for i in 1..path.len() {
            length += self.weight(path[i - 1], path[i])?;
        }
        Some(length)
        //: end
    }

    /// Returns the weight of the edge from `source` to `target`, if there is one.
    fn weight(&self, source: usize, target: usize) -> Option<i64> {
        self.edges[source]
            .iter()
            .find(|edge| edge.target == target)
            .map(|edge| edge.weight)
    }
}
