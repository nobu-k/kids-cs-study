#[track_caller]
fn check(graph: &Graph, source: usize, target: usize, expected: bool) {
    let what = format!("g.has_edge({source}, {target})");
    check_equal(&what, graph.has_edge(source, target), expected);
}

fn test_edges_that_exist() {
    let g = sample();
    check(&g, 0, 1, true);
    check(&g, 0, 2, true);
    check(&g, 4, 3, true);
}

fn test_the_direction_matters() {
    let g = sample();
    check(&g, 1, 4, true);
    check(&g, 4, 1, false);
}

fn test_a_way_is_not_an_edge() {
    check(&sample(), 0, 3, false);
}

fn test_a_node_without_neighbors() {
    check(&sample(), 3, 0, false);
}

fn main() {
    run_tests![
        test_edges_that_exist,
        test_the_direction_matters,
        test_a_way_is_not_an_edge,
        test_a_node_without_neighbors,
    ];
}
