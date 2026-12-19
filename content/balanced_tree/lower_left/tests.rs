#[track_caller]
fn check(before: Link<i32>, expected: &str) {
    let what = format!("{} after lower_left", shape(&before));
    let after = BalancedTree::lower_left(before.unwrap());
    check_node(&what, &Some(after), expected);
}

fn test_the_outer_part_is_too_high() {
    check(node(8, node(5, leaf(3), None), None), "5(3, 8)");
}

fn test_the_inner_part_is_too_high() {
    check(node(8, node(5, None, leaf(6)), None), "6(5, 8)");
}

fn test_both_parts_of_the_child_have_the_same_height() {
    check(node(8, node(5, leaf(3), leaf(6)), None), "5(3, 8(6, -))");
}

fn test_larger_trees() {
    let left = node(5, node(3, leaf(2), leaf(4)), leaf(6));
    check(node(8, left, leaf(9)), "5(3(2, 4), 8(6, 9))");
    let left = node(4, leaf(2), node(6, leaf(5), leaf(7)));
    check(node(8, left, leaf(9)), "6(4(2, 5), 8(7, 9))");
}

fn main() {
    run_tests![
        test_the_outer_part_is_too_high,
        test_the_inner_part_is_too_high,
        test_both_parts_of_the_child_have_the_same_height,
        test_larger_trees,
    ];
}
