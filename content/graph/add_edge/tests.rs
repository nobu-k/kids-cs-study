fn test_add_one_edge() {
    let mut g = Graph::new(3);
    g.add_edge(0, 2);
    check_equal("the neighbors", g.neighbors, vec![vec![2], vec![], vec![]]);
}

fn test_add_several_edges_to_a_node() {
    let mut g = Graph::new(4);
    g.add_edge(1, 3);
    g.add_edge(1, 0);
    g.add_edge(1, 2);
    let expected = vec![vec![], vec![3, 0, 2], vec![], vec![]];
    check_equal("the neighbors", g.neighbors, expected);
}

fn test_add_edges_in_both_directions() {
    let mut g = Graph::new(2);
    g.add_edge(0, 1);
    g.add_edge(1, 0);
    check_equal("the neighbors", g.neighbors, vec![vec![1], vec![0]]);
}

fn test_build_the_graph_of_the_description() {
    let mut g = Graph::new(5);
    for (source, target) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)] {
        g.add_edge(source, target);
    }
    let expected = vec![vec![1, 2], vec![3, 4], vec![4], vec![], vec![3]];
    check_equal("the neighbors", g.neighbors, expected);
}

fn main() {
    run_tests![
        test_add_one_edge,
        test_add_several_edges_to_a_node,
        test_add_edges_in_both_directions,
        test_build_the_graph_of_the_description,
    ];
}
