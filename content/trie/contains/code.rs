impl Trie {
    /// Returns whether `word` is in the trie.
    pub fn contains(&self, word: &str) -> bool {
        //: begin
        self.find_node(word).is_some_and(|node| node.is_word)
        //: end
    }
}
