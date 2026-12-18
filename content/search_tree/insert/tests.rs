fn test_insert_into_an_empty_tree() {
    let mut t = SearchTree::new();
    t.insert(5);
    check_tree(&t, "5");
}

fn test_insert_on_both_sides() {
    let mut t = SearchTree::new();
    t.insert(5);
    t.insert(2);
    t.insert(8);
    check_tree(&t, "5(2, 8)");
}

fn test_insert_deeper() {
    let mut t = SearchTree {
        root: node(5, leaf(2), leaf(8)),
    };
    t.insert(7);
    check_tree(&t, "5(2, 8(7, -))");
    t.insert(6);
    check_tree(&t, "5(2, 8(7(6, -), -))");
    t.insert(3);
    check_tree(&t, "5(2(-, 3), 8(7(6, -), -))");
}

fn test_insert_an_element_twice() {
    let mut t = sample();
    t.insert(5);
    t.insert(7);
    check_tree(&t, "5(2(1, 3), 8(7, 9))");
}

fn test_the_order_of_insertion_determines_the_shape() {
    let mut t = SearchTree::new();
    for value in [1, 2, 3, 4] {
        t.insert(value);
    }
    check_tree(&t, "1(-, 2(-, 3(-, 4)))");
}

fn main() {
    run_tests![
        test_insert_into_an_empty_tree,
        test_insert_on_both_sides,
        test_insert_deeper,
        test_insert_an_element_twice,
        test_the_order_of_insertion_determines_the_shape,
    ];
}
