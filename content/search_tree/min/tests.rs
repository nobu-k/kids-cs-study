fn test_min_at_the_bottom() {
    check_equal("t.min()", sample().min(), Some(&1));
}

fn test_min_with_a_right_child() {
    let t = SearchTree {
        root: node(5, node(2, None, leaf(3)), leaf(8)),
    };
    check_equal("t.min()", t.min(), Some(&2));
}

fn test_min_at_the_root() {
    let t = SearchTree {
        root: node(5, None, leaf(8)),
    };
    check_equal("t.min()", t.min(), Some(&5));
}

fn test_min_of_an_empty_tree() {
    let t: SearchTree<i32> = SearchTree::new();
    check_equal("t.min()", t.min(), None);
}

fn main() {
    run_tests![
        test_min_at_the_bottom,
        test_min_with_a_right_child,
        test_min_at_the_root,
        test_min_of_an_empty_tree,
    ];
}
