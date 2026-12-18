fn test_one_element() {
    let t = SearchTree { root: leaf(5) };
    check_equal("t.level_order()", t.level_order(), vec![&5]);
}

fn test_full_levels() {
    let t = sample();
    let expected = vec![&5, &2, &8, &1, &3, &7, &9];
    check_equal("t.level_order()", t.level_order(), expected);
}

fn test_missing_children() {
    let left = node(3, node(1, None, leaf(2)), None);
    let right = node(7, None, node(9, leaf(8), None));
    let t = SearchTree {
        root: node(5, left, right),
    };
    let expected = vec![&5, &3, &7, &1, &9, &2, &8];
    check_equal("t.level_order()", t.level_order(), expected);
}

fn test_empty_tree() {
    let t: SearchTree<i32> = SearchTree::new();
    check_equal("t.level_order()", t.level_order(), vec![]);
}

fn main() {
    run_tests![
        test_one_element,
        test_full_levels,
        test_missing_children,
        test_empty_tree,
    ];
}
