fn test_remove_min_without_children() {
    let mut t = sample();
    check_equal("t.remove_min()", t.remove_min(), Some(1));
    check_tree(&t, "5(2(-, 3), 8(7, 9))");
}

fn test_remove_min_with_a_right_child() {
    let mut t = SearchTree {
        root: node(5, node(1, None, node(3, leaf(2), None)), leaf(8)),
    };
    check_equal("t.remove_min()", t.remove_min(), Some(1));
    check_tree(&t, "5(3(2, -), 8)");
}

fn test_remove_the_root() {
    let mut t = SearchTree {
        root: node(5, None, node(8, leaf(7), leaf(9))),
    };
    check_equal("t.remove_min()", t.remove_min(), Some(5));
    check_tree(&t, "8(7, 9)");
}

fn test_remove_all_elements() {
    let mut t = sample();
    for value in [1, 2, 3, 5, 7, 8, 9] {
        check_equal("t.remove_min()", t.remove_min(), Some(value));
    }
    check_tree(&t, "-");
}

fn test_remove_min_from_an_empty_tree() {
    let mut t: SearchTree<i32> = SearchTree::new();
    check_equal("t.remove_min()", t.remove_min(), None);
}

fn main() {
    run_tests![
        test_remove_min_without_children,
        test_remove_min_with_a_right_child,
        test_remove_the_root,
        test_remove_all_elements,
        test_remove_min_from_an_empty_tree,
    ];
}
