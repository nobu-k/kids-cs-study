#[track_caller]
fn check(mut root: Link<i32>, expected: usize) {
    let what = format!("the height of {}", shape(&root));
    let node = root.as_mut().unwrap();
    node.height = 99; // wrong on purpose
    BalancedTree::update_height(node);
    check_equal(&what, node.height, expected);
}

fn test_no_children() {
    check(leaf(5), 1);
}

fn test_one_child() {
    check(node(5, leaf(2), None), 2);
    check(node(5, None, leaf(8)), 2);
}

fn test_two_children_with_the_same_height() {
    check(node(5, leaf(2), leaf(8)), 2);
}

fn test_two_children_with_different_heights() {
    check(node(5, node(2, leaf(1), None), leaf(8)), 3);
    check(node(5, leaf(2), node(8, None, leaf(9))), 3);
}

fn test_use_the_stored_heights() {
    let mut root = node(5, leaf(2), leaf(8)).unwrap();
    root.left.as_mut().unwrap().height = 10;
    BalancedTree::update_height(&mut root);
    let what = "the height when the left child says it has the height 10";
    check_equal(what, root.height, 11);
}

fn main() {
    run_tests![
        test_no_children,
        test_one_child,
        test_two_children_with_the_same_height,
        test_two_children_with_different_heights,
        test_use_the_stored_heights,
    ];
}
