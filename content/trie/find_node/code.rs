impl Trie {
    /// Returns the node that you reach with the letters of `text`.
    fn find_node(&self, text: &str) -> Option<&Node> {
        //: begin
        let mut node = &self.root;
        for letter in text.chars() {
            node = node.children.get(&letter)?;
        }
        Some(node)
        //: end
    }
}
