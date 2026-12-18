#[track_caller]
fn check(values: &[i32], expected: &str) {
    let t = BalancedTree::from_sorted(values);
    check_node(&format!("the tree from {values:?}"), &t.root, expected);
}

fn test_full_trees() {
    check(&[5], "5");
    check(&[2, 5, 8], "5(2, 8)");
    check(&[1, 2, 3, 4, 5, 6, 7], "4(2(1, 3), 6(5, 7))");
}

fn test_other_numbers_of_elements() {
    check(&[2, 5], "5(2, -)");
    check(&[1, 2, 3, 4], "3(2(1, -), 4)");
    check(&[1, 2, 3, 4, 5], "3(2(1, -), 5(4, -))");
}

fn test_no_elements() {
    check(&[], "-");
}

fn test_many_elements() {
    let values: Vec<i32> = (0..1000).collect();
    let t = BalancedTree::from_sorted(&values);
    check_balance(&t.root);
    check_equal("the height", check_heights(&t.root), 10);
    check_equal("the elements", elements(&t.root), values);
}

fn main() {
    run_tests![
        test_full_trees,
        test_other_numbers_of_elements,
        test_no_elements,
        test_many_elements,
    ];
}
