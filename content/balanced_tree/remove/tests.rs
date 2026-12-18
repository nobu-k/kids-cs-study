/// Creates the tree 4(2(1, 3), 6(5, 7)).
fn seven_elements() -> BalancedTree<i32> {
    BalancedTree {
        root: node(4, node(2, leaf(1), leaf(3)), node(6, leaf(5), leaf(7))),
    }
}

/// Creates the tree 5(3(2, 4), 7).
fn five_elements() -> BalancedTree<i32> {
    BalancedTree {
        root: node(5, node(3, leaf(2), leaf(4)), leaf(7)),
    }
}

fn test_remove_without_rotations() {
    let mut t = seven_elements();
    t.remove(&1);
    check_node("the tree without 1", &t.root, "4(2(-, 3), 6(5, 7))");
    t.remove(&2);
    check_node("the tree without 1 and 2", &t.root, "4(3, 6(5, 7))");
}

fn test_remove_a_node_with_two_children() {
    let mut t = seven_elements();
    t.remove(&4);
    check_node("the tree without 4", &t.root, "5(2(1, 3), 6(-, 7))");
}

fn test_remove_with_a_rotation() {
    let mut t = five_elements();
    t.remove(&7);
    check_node("the tree without 7", &t.root, "3(2, 5(4, -))");
}

fn test_rotation_at_the_node_whose_element_is_replaced() {
    let mut t = five_elements();
    t.remove(&5);
    check_node("the tree without 5", &t.root, "3(2, 7(4, -))");
}

fn test_remove_the_last_element() {
    let mut t = BalancedTree { root: leaf(5) };
    t.remove(&5);
    check_node("the tree", &t.root, "-");
}

fn test_remove_an_element_that_is_not_there() {
    let mut t = seven_elements();
    t.remove(&9);
    check_node("the tree", &t.root, "4(2(1, 3), 6(5, 7))");
}

fn test_remove_many_elements() {
    let mut t = BalancedTree::new();
    for value in 0..101 {
        t.insert(value);
    }
    for i in 0..50 {
        t.remove(&((i * 37) % 101));
        check_balance(&t.root);
    }
    let mut expected: Vec<i32> = (50..101).map(|i| (i * 37) % 101).collect();
    expected.sort();
    check_equal("the elements", elements(&t.root), expected);
}

fn main() {
    run_tests![
        test_remove_without_rotations,
        test_remove_a_node_with_two_children,
        test_remove_with_a_rotation,
        test_rotation_at_the_node_whose_element_is_replaced,
        test_remove_the_last_element,
        test_remove_an_element_that_is_not_there,
        test_remove_many_elements,
    ];
}
