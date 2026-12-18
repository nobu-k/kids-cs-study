#[track_caller]
fn check_insert(values: &[i32], expected: &str) {
    let mut t = BalancedTree::new();
    for &value in values {
        t.insert(value);
    }
    let what = format!("the tree after inserting {values:?}");
    check_node(&what, &t.root, expected);
}

fn test_insert_without_rotations() {
    check_insert(&[5], "5");
    check_insert(&[5, 2, 8, 9], "5(2, 8(-, 9))");
}

fn test_insert_with_one_rotation() {
    check_insert(&[1, 2, 3], "2(1, 3)");
    check_insert(&[3, 2, 1], "2(1, 3)");
}

fn test_insert_with_two_rotations() {
    check_insert(&[1, 3, 2], "2(1, 3)");
    check_insert(&[3, 1, 2], "2(1, 3)");
}

fn test_insert_in_ascending_order() {
    check_insert(&[1, 2, 3, 4, 5, 6, 7], "4(2(1, 3), 6(5, 7))");
}

fn test_insert_an_element_twice() {
    check_insert(&[5, 2, 8, 2, 5], "5(2, 8)");
}

fn test_insert_many_elements() {
    let mut t = BalancedTree::new();
    for value in 0..1000 {
        t.insert(value);
    }
    check_balance(&t.root);
    check_equal("the height", check_heights(&t.root), 10);
}

fn test_insert_many_elements_in_mixed_order() {
    let mut t = BalancedTree::new();
    for i in 0..101 {
        t.insert((i * 37) % 101);
        check_balance(&t.root);
    }
    let expected: Vec<i32> = (0..101).collect();
    check_equal("the elements", elements(&t.root), expected);
}

fn main() {
    run_tests![
        test_insert_without_rotations,
        test_insert_with_one_rotation,
        test_insert_with_two_rotations,
        test_insert_in_ascending_order,
        test_insert_an_element_twice,
        test_insert_many_elements,
        test_insert_many_elements_in_mixed_order,
    ];
}
