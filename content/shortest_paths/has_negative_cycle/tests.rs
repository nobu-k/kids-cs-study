#[track_caller]
fn check(graph: &Graph, start: usize, expected: bool) {
    let what = format!("g.has_negative_cycle({start})");
    check_equal(&what, graph.has_negative_cycle(start), expected);
}

fn test_a_negative_cycle() {
    let g = graph_of(4, &[(0, 1, 5), (1, 2, 1), (2, 3, -3), (3, 1, 1)]);
    check(&g, 0, true);
    check(&g, 2, true);
}

fn test_no_cycle() {
    check(&sample(), 0, false);
    check(&graph_of(3, &[(0, 1, -2), (1, 2, -3)]), 0, false);
}

fn test_a_cycle_with_a_positive_length() {
    let g = graph_of(3, &[(0, 1, 2), (1, 2, -3), (2, 0, 2)]);
    check(&g, 0, false);
}

fn test_a_cycle_with_the_length_0() {
    let g = graph_of(3, &[(0, 1, 2), (1, 2, -3), (2, 0, 1)]);
    check(&g, 0, false);
}

fn test_a_negative_cycle_that_cannot_be_reached() {
    let g = graph_of(4, &[(0, 1, 1), (2, 3, -2), (3, 2, 1), (2, 0, 1)]);
    check(&g, 0, false);
    check(&g, 2, true);
}

fn test_an_edge_from_a_node_to_itself() {
    check(&graph_of(2, &[(0, 1, 1), (1, 1, -1)]), 0, true);
}

fn main() {
    run_tests![
        test_a_negative_cycle,
        test_no_cycle,
        test_a_cycle_with_a_positive_length,
        test_a_cycle_with_the_length_0,
        test_a_negative_cycle_that_cannot_be_reached,
        test_an_edge_from_a_node_to_itself,
    ];
}
