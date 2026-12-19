/// Creates a trie without using the method insert.
fn trie_of(words: &[&str]) -> Trie {
    let mut trie = Trie::new();
    for word in words {
        let mut node = &mut trie.root;
        for letter in word.chars() {
            node = node.children.entry(letter).or_default();
        }
        node.is_word = true;
    }
    trie
}

/// Returns the letters on the way to each node below `node`, with * after a word.
fn describe(node: &Node, beginning: &str) -> Vec<String> {
    let mut result = Vec::new();
    for (letter, child) in &node.children {
        let text = format!("{beginning}{letter}");
        let mark = if child.is_word { "*" } else { "" };
        result.push(format!("{text}{mark}"));
        result.extend(describe(child, &text));
    }
    result
}
