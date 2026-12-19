#[track_caller]
fn check(tree: Link<i32>, expected: &str) {
    let what = format!("{} after remove_root", shape(&tree));
    let rest = SearchTree::remove_root(tree.unwrap());
    check_equal(&what, shape(&rest).as_str(), expected);
}

fn test_no_children() {
    check(leaf(5), "-");
}

fn test_one_child() {
    check(node(5, node(2, leaf(1), None), None), "2(1, -)");
    check(node(5, None, node(8, None, leaf(9))), "8(-, 9)");
}

fn test_two_children() {
    check(node(5, leaf(2), leaf(8)), "8(2, -)");
}

fn test_the_smallest_element_is_deeper() {
    check(sample().root, "7(2(1, 3), 8(-, 9))");
}

fn test_the_smallest_element_has_a_child() {
    let right = node(9, node(6, None, leaf(7)), None);
    check(node(5, leaf(2), right), "6(2, 9(7, -))");
}

fn main() {
    run_tests![
        test_no_children,
        test_one_child,
        test_two_children,
        test_the_smallest_element_is_deeper,
        test_the_smallest_element_has_a_child,
    ];
}
