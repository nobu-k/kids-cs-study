fn test_connect_two_nodes() {
    let mut g = Graph::new(3);
    g.connect(0, 2);
    let expected = vec![vec![2], vec![], vec![0]];
    check_equal("the neighbors", sorted_neighbors(&g), expected);
}

fn test_the_order_does_not_matter() {
    let mut g = Graph::new(3);
    g.connect(2, 0);
    let expected = vec![vec![2], vec![], vec![0]];
    check_equal("the neighbors", sorted_neighbors(&g), expected);
}

fn test_connect_several_nodes() {
    let mut g = Graph::new(4);
    for (a, b) in [(0, 1), (0, 2), (1, 2), (2, 3)] {
        g.connect(a, b);
    }
    let expected = vec![vec![1, 2], vec![0, 2], vec![0, 1, 3], vec![2]];
    check_equal("the neighbors", sorted_neighbors(&g), expected);
}

fn main() {
    run_tests![
        test_connect_two_nodes,
        test_the_order_does_not_matter,
        test_connect_several_nodes,
    ];
}
