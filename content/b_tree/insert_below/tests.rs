fn tree_of(keys: &[u32]) -> Node {
    keys.iter()
        .fold(Node::leaf(&[]), |root, &key| insert(root, key))
}

#[track_caller]
fn check(keys: &[u32], expected: &str) {
    let what = format!("the tree after inserting {keys:?}");
    check_equal(&what, text_of(&tree_of(keys)).as_str(), expected);
}

fn test_into_a_leaf() {
    check(&[30, 10, 20], "(10 20 30)");
}

fn test_the_root_is_divided() {
    check(&[10, 20, 30, 40, 50], "(30 | (10 20) (40 50))");
}

fn test_a_leaf_is_divided() {
    let expected = "(30 60 | (10 20) (40 50) (70 80))";
    check(&[10, 20, 30, 40, 50, 60, 70, 80], expected);
}

fn test_many_keys() {
    let keys: Vec<u32> = (0..1000).map(|number| number * 37 % 1000).collect();
    let root = tree_of(&keys);
    let all = keys.iter().all(|&key| contains(&root, key));
    check_equal("Are all keys in the tree?", all, true);
    let (mut depth, mut node) = (1, &root);
    while let Some(child) = node.children.first() {
        (depth, node) = (depth + 1, child);
    }
    check_equal(
        "Are at most 6 levels enough for 1000 keys?",
        depth <= 6,
        true,
    );
}

fn main() {
    run_tests![
        test_into_a_leaf,
        test_the_root_is_divided,
        test_a_leaf_is_divided,
        test_many_keys,
    ];
}
