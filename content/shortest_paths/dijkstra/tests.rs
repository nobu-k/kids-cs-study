#[track_caller]
fn check(graph: &Graph, start: usize, expected: &[Option<i64>]) {
    let what = format!("g.dijkstra({start})");
    check_equal(&what, graph.dijkstra(start), expected.to_vec());
}

fn test_the_sample() {
    check(&sample(), 0, &[0, 3, 1, 8].map(Some));
}

fn test_nodes_that_cannot_be_reached() {
    check(&sample(), 1, &[None, Some(0), None, Some(5)]);
}

fn test_the_way_with_more_steps_is_shorter() {
    let edges = [(0, 4, 10), (0, 1, 2), (1, 2, 2), (2, 3, 2), (3, 4, 2)];
    check(&graph_of(5, &edges), 0, &[0, 2, 4, 6, 8].map(Some));
}

fn test_an_improvement_must_reach_the_nodes_behind() {
    // 1 is found with distance 5 first, then with 2. That improves 2 and 3 as well.
    let edges = [(0, 1, 5), (0, 4, 1), (4, 1, 1), (1, 2, 1), (2, 3, 1)];
    check(&graph_of(5, &edges), 0, &[0, 2, 3, 4, 1].map(Some));
}

fn test_edges_without_costs() {
    let g = graph_of(3, &[(0, 1, 0), (1, 2, 0), (2, 0, 0)]);
    check(&g, 0, &[0, 0, 0].map(Some));
}

fn test_a_single_node() {
    check(&Graph::new(1), 0, &[Some(0)]);
}

fn test_many_roads() {
    let g = many_roads();
    for start in [0, 17, 42] {
        let distances = g.dijkstra(start);
        let expected = distances_by_trying(&g, start);
        for goal in 0..g.len() {
            let what = format!("the distance from {start} to {goal}");
            check_equal(&what, distances[goal], expected[goal]);
        }
    }
}

fn main() {
    run_tests![
        test_the_sample,
        test_nodes_that_cannot_be_reached,
        test_the_way_with_more_steps_is_shorter,
        test_an_improvement_must_reach_the_nodes_behind,
        test_edges_without_costs,
        test_a_single_node,
        test_many_roads,
    ];
}
