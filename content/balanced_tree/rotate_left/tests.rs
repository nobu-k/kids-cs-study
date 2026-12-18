#[track_caller]
fn check(before: Link<i32>, expected: &str) {
    let what = format!("{} after the rotation", shape(&before));
    let after = BalancedTree::rotate_left(before.unwrap());
    check_node(&what, &Some(after), expected);
}

fn test_rotate_three_nodes() {
    check(node(3, None, node(6, None, leaf(8))), "6(3, 8)");
}

fn test_rotate_five_nodes() {
    check(node(3, leaf(2), node(6, leaf(5), leaf(8))), "6(3(2, 5), 8)");
}

fn test_rotate_two_nodes() {
    check(node(3, None, leaf(6)), "6(3, -)");
}

fn test_the_middle_tree_moves_as_a_whole() {
    let middle = node(6, leaf(5), leaf(7));
    let before = node(3, None, node(8, middle, leaf(9)));
    check(before, "8(3(-, 6(5, 7)), 9)");
}

fn main() {
    run_tests![
        test_rotate_three_nodes,
        test_rotate_five_nodes,
        test_rotate_two_nodes,
        test_the_middle_tree_moves_as_a_whole,
    ];
}
