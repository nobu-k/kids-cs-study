impl Trie {
    /// Returns all words that start with `beginning`, in alphabetical order.
    pub fn complete(&self, beginning: &str) -> Vec<String> {
        //: begin
        let mut result = Vec::new();
        if let Some(node) = self.find_node(beginning) {
            Self::collect(node, beginning, &mut result);
        }
        result
        //: end
    }
}
