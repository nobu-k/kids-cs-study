fn test_remove_a_node_without_children() {
    let mut t = sample();
    t.remove(&3);
    check_tree(&t, "5(2(1, -), 8(7, 9))");
}

fn test_remove_a_node_with_one_child() {
    let mut t = SearchTree {
        root: node(5, node(2, leaf(1), None), node(8, None, leaf(9))),
    };
    t.remove(&2);
    check_tree(&t, "5(1, 8(-, 9))");
    t.remove(&8);
    check_tree(&t, "5(1, 9)");
}

fn test_remove_a_node_with_two_children() {
    let mut t = sample();
    t.remove(&5);
    check_tree(&t, "7(2(1, 3), 8(-, 9))");
    t.remove(&2);
    check_tree(&t, "7(3(1, -), 8(-, 9))");
}

fn test_remove_the_last_element() {
    let mut t = SearchTree { root: leaf(5) };
    t.remove(&5);
    check_tree(&t, "-");
}

fn test_remove_an_element_that_is_not_there() {
    let mut t = sample();
    t.remove(&4);
    check_tree(&t, "5(2(1, 3), 8(7, 9))");
}

fn test_remove_many_elements() {
    let mut t = SearchTree::new();
    for i in 0..101 {
        t.insert((i * 37) % 101);
    }
    for value in (0..101).step_by(2) {
        t.remove(&value);
    }
    let expected: Vec<i32> = (1..101).step_by(2).collect();
    check_equal("the elements", t.in_order(), expected.iter().collect());
}

fn main() {
    run_tests![
        test_remove_a_node_without_children,
        test_remove_a_node_with_one_child,
        test_remove_a_node_with_two_children,
        test_remove_the_last_element,
        test_remove_an_element_that_is_not_there,
        test_remove_many_elements,
    ];
}
