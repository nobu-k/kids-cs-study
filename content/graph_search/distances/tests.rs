#[track_caller]
fn check_distances(graph: &Graph, start: usize, expected: &[i32]) {
    // -1 stands for None.
    let expected = expected.iter().map(|&d| usize::try_from(d).ok()).collect();
    let what = format!("g.distances({start})");
    check_equal(&what, graph.distances(start), expected);
}

fn test_distances_along_a_single_way() {
    let g = directed(4, &[(0, 1), (1, 2), (2, 3)]);
    check_distances(&g, 0, &[0, 1, 2, 3]);
}

fn test_the_shortest_way_counts() {
    check_distances(&sample(), 0, &[0, 1, 1, 2, 2]);
    // The way 0, 1, 2, 3 is longer than the direct edge.
    let g = directed(4, &[(0, 1), (1, 2), (2, 3), (0, 3)]);
    check_distances(&g, 0, &[0, 1, 2, 1]);
}

fn test_nodes_that_cannot_be_reached() {
    check_distances(&sample(), 2, &[-1, -1, 0, 2, 1]);
}

fn test_distances_in_a_circle() {
    let g = undirected(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
    check_distances(&g, 0, &[0, 1, 2, 3, 2, 1]);
}

fn test_a_single_node() {
    check_distances(&Graph::new(1), 0, &[0]);
}

fn main() {
    run_tests![
        test_distances_along_a_single_way,
        test_the_shortest_way_counts,
        test_nodes_that_cannot_be_reached,
        test_distances_in_a_circle,
        test_a_single_node,
    ];
}
