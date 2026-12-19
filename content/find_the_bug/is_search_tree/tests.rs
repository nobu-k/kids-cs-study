/// Returns the tree as text: the value, and the two sides in brackets.
fn describe(node: &Option<Box<Node>>) -> String {
    match node {
        None => "-".to_owned(),
        Some(node) if node.left.is_none() && node.right.is_none() => node.value.to_string(),
        Some(node) => format!(
            "{}({} {})",
            node.value,
            describe(&node.left),
            describe(&node.right)
        ),
    }
}

fn node(value: i64, left: Option<Box<Node>>, right: Option<Box<Node>>) -> Option<Box<Node>> {
    Some(Box::new(Node { value, left, right }))
}

fn leaf(value: i64) -> Option<Box<Node>> {
    node(value, None, None)
}

#[track_caller]
fn check(tree: Option<Box<Node>>, expected: bool) {
    let what = format!("is_search_tree({})", describe(&tree));
    check_equal(&what, is_search_tree(&tree, SMALLEST, LARGEST), expected);
}

fn test_an_empty_tree() {
    check(None, true);
}

fn test_a_search_tree() {
    let left = node(3, leaf(1), leaf(4));
    check(node(5, left, node(8, leaf(7), leaf(9))), true);
}

fn test_a_wrong_child() {
    check(node(5, leaf(6), leaf(8)), false);
    check(node(5, leaf(3), leaf(2)), false);
}

fn test_a_small_number_on_the_right_side() {
    check(node(5, leaf(3), node(8, leaf(4), leaf(9))), false);
}

fn test_a_large_number_on_the_left_side() {
    check(node(5, node(3, leaf(1), leaf(6)), leaf(8)), false);
}

fn main() {
    run_tests![
        test_an_empty_tree,
        test_a_search_tree,
        test_a_wrong_child,
        test_a_small_number_on_the_right_side,
        test_a_large_number_on_the_left_side,
    ];
}
