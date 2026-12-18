fn test_one_element() {
    let t = SearchTree { root: leaf(5) };
    check_equal("t.in_order()", t.in_order(), vec![&5]);
}

fn test_three_elements() {
    let t = SearchTree {
        root: node(5, leaf(2), leaf(8)),
    };
    check_equal("t.in_order()", t.in_order(), vec![&2, &5, &8]);
}

fn test_several_levels() {
    let t = sample();
    let expected = vec![&1, &2, &3, &5, &7, &8, &9];
    check_equal("t.in_order()", t.in_order(), expected);
}

fn test_missing_children() {
    let t = SearchTree {
        root: node(
            5,
            node(1, None, leaf(3)),
            node(8, node(6, None, leaf(7)), None),
        ),
    };
    let expected = vec![&1, &3, &5, &6, &7, &8];
    check_equal("t.in_order()", t.in_order(), expected);
}

fn test_empty_tree() {
    let t: SearchTree<i32> = SearchTree::new();
    check_equal("t.in_order()", t.in_order(), vec![]);
}

fn main() {
    run_tests![
        test_one_element,
        test_three_elements,
        test_several_levels,
        test_missing_children,
        test_empty_tree,
    ];
}
