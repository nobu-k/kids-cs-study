#[track_caller]
fn check(graph: &Graph, start: usize, expected: &[Option<i64>]) {
    let what = format!("g.bellman_ford({start})");
    check_equal(&what, graph.bellman_ford(start), expected.to_vec());
}

fn test_positive_weights() {
    check(&sample(), 0, &[0, 3, 1, 8].map(Some));
}

fn test_a_negative_weight() {
    let g = graph_of(3, &[(0, 1, 2), (0, 2, 3), (2, 1, -2)]);
    check(&g, 0, &[0, 1, 3].map(Some));
}

fn test_nodes_that_cannot_be_reached() {
    let g = graph_of(4, &[(0, 1, -5), (2, 1, -9), (2, 3, 1)]);
    check(&g, 0, &[Some(0), Some(-5), None, None]);
}

fn test_a_way_that_needs_all_rounds() {
    // The way leads from 5 down to 0.
    let edges = [(5, 4, 1), (4, 3, 2), (3, 2, -4), (2, 1, 3), (1, 0, 1)];
    check(&graph_of(6, &edges), 5, &[3, 2, -1, 3, 1, 0].map(Some));
}

fn test_a_cycle_whose_length_is_not_negative() {
    let g = graph_of(3, &[(0, 1, 4), (1, 2, -3), (2, 0, -1)]);
    check(&g, 0, &[0, 4, 1].map(Some));
}

fn test_many_roads() {
    let g = many_roads();
    let distances = g.bellman_ford(0);
    let expected = distances_by_trying(&g, 0);
    for goal in 0..g.len() {
        let what = format!("the distance from 0 to {goal}");
        check_equal(&what, distances[goal], expected[goal]);
    }
}

fn main() {
    run_tests![
        test_positive_weights,
        test_a_negative_weight,
        test_nodes_that_cannot_be_reached,
        test_a_way_that_needs_all_rounds,
        test_a_cycle_whose_length_is_not_negative,
        test_many_roads,
    ];
}
