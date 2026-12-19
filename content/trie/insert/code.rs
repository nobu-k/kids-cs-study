impl Trie {
    /// Adds `word`.
    pub fn insert(&mut self, word: &str) {
        //: begin
        let mut node = &mut self.root;
        for letter in word.chars() {
            node = node.children.entry(letter).or_default();
        }
        node.is_word = true;
        //: end
    }
}
