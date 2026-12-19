/// Writes a tree like (10 20 | (1 5) (12) (30 40)).
fn text_of(node: &Node) -> String {
    let keys: Vec<String> = node.keys.iter().map(u32::to_string).collect();
    let children: Vec<String> = node.children.iter().map(text_of).collect();
    if children.is_empty() {
        format!("({})", keys.join(" "))
    } else {
        format!("({} | {})", keys.join(" "), children.join(" "))
    }
}

/// The tree of the first section.
fn example() -> Node {
    let leaves: [&[u32]; 3] = [&[5, 10], &[30, 35, 40], &[60, 70]];
    Node {
        keys: vec![20, 50],
        children: leaves.map(Node::leaf).to_vec(),
    }
}
