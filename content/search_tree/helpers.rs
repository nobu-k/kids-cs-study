/// Creates a node without children.
fn leaf(value: i32) -> Link<i32> {
    node(value, None, None)
}

/// Creates a node.
fn node(value: i32, left: Link<i32>, right: Link<i32>) -> Link<i32> {
    Some(Box::new(Node { value, left, right }))
}

/// Creates the tree 5(2(1, 3), 8(7, 9)).
fn sample() -> SearchTree<i32> {
    SearchTree {
        root: node(5, node(2, leaf(1), leaf(3)), node(8, leaf(7), leaf(9))),
    }
}

/// Describes a tree: 5(2, 8) is a 5 with the children 2 and 8.
fn shape(link: &Link<i32>) -> String {
    match link {
        None => "-".to_string(),
        Some(node) if node.left.is_none() && node.right.is_none() => node.value.to_string(),
        Some(node) => {
            let (left, right) = (shape(&node.left), shape(&node.right));
            format!("{}({left}, {right})", node.value)
        }
    }
}

#[track_caller]
fn check_tree(tree: &SearchTree<i32>, expected: &str) {
    check_equal("the tree", shape(&tree.root), expected.to_string());
}
