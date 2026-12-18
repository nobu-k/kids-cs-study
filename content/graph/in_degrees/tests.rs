fn test_in_degrees_of_the_sample() {
    let expected = vec![0, 1, 1, 2, 2];
    check_equal("g.in_degrees()", sample().in_degrees(), expected);
}

fn test_in_degrees_without_edges() {
    check_equal("g.in_degrees()", Graph::new(3).in_degrees(), vec![0, 0, 0]);
}

fn test_all_edges_lead_to_one_node() {
    let g = graph_with(&[&[2], &[2], &[], &[2]]);
    check_equal("g.in_degrees()", g.in_degrees(), vec![0, 0, 3, 0]);
}

fn test_an_edge_to_the_node_itself() {
    let g = graph_with(&[&[0, 1], &[]]);
    check_equal("g.in_degrees()", g.in_degrees(), vec![1, 1]);
}

fn main() {
    run_tests![
        test_in_degrees_of_the_sample,
        test_in_degrees_without_edges,
        test_all_edges_lead_to_one_node,
        test_an_edge_to_the_node_itself,
    ];
}
