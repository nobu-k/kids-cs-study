impl Trie {
    /// Returns all words in alphabetical order.
    pub fn words(&self) -> Vec<String> {
        let mut result = Vec::new();
        Self::collect(&self.root, "", &mut result);
        result
    }

    /// Appends the words below `node` to `result`. `beginning` are the letters on the way to it.
    fn collect(node: &Node, beginning: &str, result: &mut Vec<String>) {
        //: begin
        if node.is_word {
            result.push(beginning.to_owned());
        }
        for (letter, child) in &node.children {
            Self::collect(child, &format!("{beginning}{letter}"), result);
        }
        //: end
    }
}
