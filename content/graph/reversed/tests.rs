#[track_caller]
fn check_reversed(graph: &Graph, expected: &[&[usize]]) {
    let result = sorted_neighbors(&graph.reversed());
    let expected = graph_with(expected).neighbors;
    check_equal("the neighbors in the new graph", result, expected);
}

fn test_reverse_one_edge() {
    check_reversed(&graph_with(&[&[1], &[]]), &[&[], &[0]]);
}

fn test_reverse_the_sample() {
    check_reversed(&sample(), &[&[], &[0], &[0], &[1, 4], &[1, 2]]);
}

fn test_nodes_without_edges_are_kept() {
    check_reversed(&Graph::new(3), &[&[], &[], &[]]);
}

fn main() {
    run_tests![
        test_reverse_one_edge,
        test_reverse_the_sample,
        test_nodes_without_edges_are_kept,
    ];
}
