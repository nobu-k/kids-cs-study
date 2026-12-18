fn test_remove_min_without_rotations() {
    let mut t = BalancedTree {
        root: node(5, node(2, leaf(1), None), leaf(8)),
    };
    check_equal("t.remove_min()", t.remove_min(), Some(1));
    check_node("the tree", &t.root, "5(2, 8)");
}

fn test_remove_min_with_a_right_child() {
    let mut t = BalancedTree {
        root: node(5, node(2, None, leaf(3)), leaf(8)),
    };
    check_equal("t.remove_min()", t.remove_min(), Some(2));
    check_node("the tree", &t.root, "5(3, 8)");
}

fn test_remove_min_with_a_rotation() {
    let mut t = BalancedTree {
        root: node(2, leaf(1), node(4, leaf(3), leaf(5))),
    };
    check_equal("t.remove_min()", t.remove_min(), Some(1));
    check_node("the tree", &t.root, "4(2(-, 3), 5)");
}

/// A tree with the elements from `low` to `high`, in which all levels are full.
fn full(low: i32, high: i32) -> Link<i32> {
    if low > high {
        return None;
    }
    let middle = (low + high) / 2;
    node(middle, full(low, middle - 1), full(middle + 1, high))
}

fn test_remove_all_elements() {
    let mut t = BalancedTree { root: full(1, 31) };
    for value in 1..32 {
        check_equal("t.remove_min()", t.remove_min(), Some(value));
        check_balance(&t.root);
    }
    check_node("the tree", &t.root, "-");
}

fn test_remove_min_from_an_empty_tree() {
    let mut t: BalancedTree<i32> = BalancedTree::new();
    check_equal("t.remove_min()", t.remove_min(), None);
}

fn main() {
    run_tests![
        test_remove_min_without_rotations,
        test_remove_min_with_a_right_child,
        test_remove_min_with_a_rotation,
        test_remove_all_elements,
        test_remove_min_from_an_empty_tree,
    ];
}
