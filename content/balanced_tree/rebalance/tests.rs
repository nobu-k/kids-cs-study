#[track_caller]
fn check(before: Link<i32>, expected: &str) {
    let what = format!("{} after rebalance", shape(&before));
    let after = BalancedTree::rebalance(before.unwrap());
    check_node(&what, &Some(after), expected);
}

fn test_balanced_trees_stay_as_they_are() {
    check(leaf(5), "5");
    check(node(5, leaf(2), None), "5(2, -)");
    check(node(5, leaf(2), node(8, None, leaf(9))), "5(2, 8(-, 9))");
}

fn test_update_the_height_of_a_balanced_tree() {
    let mut root = node(5, leaf(2), leaf(8));
    root.as_mut().unwrap().height = 99; // wrong on purpose
    check(root, "5(2, 8)");
}

fn test_left_side_too_high() {
    check(node(8, node(5, leaf(3), None), None), "5(3, 8)");
}

fn test_right_side_too_high() {
    check(node(3, None, node(6, None, leaf(8))), "6(3, 8)");
}

fn test_inner_part_of_the_left_side_too_high() {
    check(node(8, node(5, None, leaf(6)), None), "6(5, 8)");
}

fn test_inner_part_of_the_right_side_too_high() {
    check(node(3, None, node(8, leaf(6), None)), "6(3, 8)");
}

fn test_both_parts_of_the_child_have_the_same_height() {
    check(node(8, node(5, leaf(3), leaf(6)), None), "5(3, 8(6, -))");
    check(node(3, None, node(6, leaf(5), leaf(8))), "6(3(-, 5), 8)");
}

fn test_larger_trees() {
    let left = node(4, leaf(2), node(6, leaf(5), leaf(7)));
    check(node(8, left, leaf(9)), "6(4(2, 5), 8(7, 9))");
    let right = node(6, node(4, leaf(3), leaf(5)), leaf(8));
    check(node(2, leaf(1), right), "4(2(1, 3), 6(5, 8))");
}

fn main() {
    run_tests![
        test_balanced_trees_stay_as_they_are,
        test_update_the_height_of_a_balanced_tree,
        test_left_side_too_high,
        test_right_side_too_high,
        test_inner_part_of_the_left_side_too_high,
        test_inner_part_of_the_right_side_too_high,
        test_both_parts_of_the_child_have_the_same_height,
        test_larger_trees,
    ];
}
