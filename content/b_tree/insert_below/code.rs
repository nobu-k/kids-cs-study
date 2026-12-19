/// Inserts a key into a tree, and returns its root.
fn insert(mut root: Node, key: u32) -> Node {
    match insert_below(&mut root, key) {
        None => root,
        Some((middle, right)) => Node {
            keys: vec![middle],
            children: vec![root, right],
        },
    }
}

/// Inserts a key. Returns the result of `split` if the node was divided.
fn insert_below(node: &mut Node, key: u32) -> Option<(u32, Node)> {
    let position = node.keys.partition_point(|&other| other < key);
    //: bug
    // TODO: insert the key here or into a child
    //: begin
    if node.children.is_empty() {
        node.keys.insert(position, key);
    } else if let Some((middle, right)) = insert_below(&mut node.children[position], key) {
        node.keys.insert(position, middle);
        node.children.insert(position + 1, right);
    }
    //: end
    (node.keys.len() > MAX_KEYS).then(|| split(node))
}
