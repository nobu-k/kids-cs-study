impl Trie {
    /// Removes `word`. Returns false if it is not in the trie.
    pub fn remove(&mut self, word: &str) -> bool {
        let letters: Vec<char> = word.chars().collect();
        Self::remove_from(&mut self.root, &letters)
    }

    /// Removes the word that you reach from `node` with the letters of `rest`.
    fn remove_from(node: &mut Node, rest: &[char]) -> bool {
        //: begin
        if rest.is_empty() {
            let was_word = node.is_word;
            node.is_word = false;
            return was_word;
        }
        let Some(child) = node.children.get_mut(&rest[0]) else {
            return false;
        };
        if !Self::remove_from(child, &rest[1..]) {
            return false;
        }
        if !child.is_word && child.children.is_empty() {
            node.children.remove(&rest[0]);
        }
        true
        //: end
    }
}
