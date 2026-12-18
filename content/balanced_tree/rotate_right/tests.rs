#[track_caller]
fn check(before: Link<i32>, expected: &str) {
    let what = format!("{} after the rotation", shape(&before));
    let after = BalancedTree::rotate_right(before.unwrap());
    check_node(&what, &Some(after), expected);
}

fn test_rotate_three_nodes() {
    check(node(8, node(5, leaf(3), None), None), "5(3, 8)");
}

fn test_rotate_five_nodes() {
    check(node(8, node(5, leaf(3), leaf(6)), leaf(9)), "5(3, 8(6, 9))");
}

fn test_rotate_two_nodes() {
    check(node(8, leaf(5), None), "5(-, 8)");
}

fn test_the_middle_tree_moves_as_a_whole() {
    let middle = node(6, leaf(5), leaf(7));
    let before = node(8, node(4, leaf(3), middle), None);
    check(before, "4(3, 8(6(5, 7), -))");
}

fn main() {
    run_tests![
        test_rotate_three_nodes,
        test_rotate_five_nodes,
        test_rotate_two_nodes,
        test_the_middle_tree_moves_as_a_whole,
    ];
}
