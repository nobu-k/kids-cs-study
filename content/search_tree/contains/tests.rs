fn test_contains_all_elements() {
    let t = sample();
    for value in [1, 2, 3, 5, 7, 8, 9] {
        check_equal(&format!("t.contains(&{value})"), t.contains(&value), true);
    }
}

fn test_contains_nothing_else() {
    let t = sample();
    for value in [0, 4, 6, 10] {
        check_equal(&format!("t.contains(&{value})"), t.contains(&value), false);
    }
}

fn test_empty_tree() {
    let t: SearchTree<i32> = SearchTree::new();
    check_equal("t.contains(&5)", t.contains(&5), false);
}

fn test_search_only_on_one_side() {
    // This is not a correct search tree: the 9 is on the wrong side.
    let t = SearchTree {
        root: node(5, leaf(9), leaf(8)),
    };
    let what = "t.contains(&9) when it is on the wrong side";
    check_equal(what, t.contains(&9), false);
}

fn main() {
    run_tests![
        test_contains_all_elements,
        test_contains_nothing_else,
        test_empty_tree,
        test_search_only_on_one_side,
    ];
}
