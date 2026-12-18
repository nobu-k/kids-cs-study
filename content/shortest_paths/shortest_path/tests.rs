#[track_caller]
fn check(graph: &Graph, start: usize, goal: usize, expected: &[usize]) {
    let what = format!("g.shortest_path({start}, {goal})");
    let path = graph.shortest_path(start, goal);
    check_equal(&what, path, Some(expected.to_vec()));
}

fn test_previous_nodes_of_the_sample() {
    let expected = vec![None, Some(2), Some(0), Some(1)];
    check_equal("g.previous_nodes(0)", sample().previous_nodes(0), expected);
}

fn test_the_way_through_the_sample() {
    check(&sample(), 0, 3, &[0, 2, 1, 3]);
    check(&sample(), 0, 1, &[0, 2, 1]);
}

fn test_there_is_no_way() {
    let path = sample().shortest_path(3, 0);
    check_equal("g.shortest_path(3, 0)", path, None);
}

fn test_start_and_goal_are_the_same() {
    check(&sample(), 2, 2, &[2]);
}

fn test_a_direct_edge_that_is_a_detour() {
    let edges = [(0, 4, 10), (0, 1, 2), (1, 2, 2), (2, 3, 2), (3, 4, 2)];
    check(&graph_of(5, &edges), 0, 4, &[0, 1, 2, 3, 4]);
}

fn test_the_ways_are_as_long_as_the_distances() {
    let g = many_roads();
    let weight = |a: usize, b: usize| {
        let edge = g.edges[a].iter().find(|edge| edge.target == b);
        edge.expect("the way uses an edge that does not exist")
            .weight
    };
    for (goal, distance) in distances_by_trying(&g, 0).into_iter().enumerate() {
        let path = g.shortest_path(0, goal).expect("there is a way");
        let length: i64 = (1..path.len()).map(|i| weight(path[i - 1], path[i])).sum();
        let what = format!("the length of the way {path:?}");
        check_equal(&what, Some(length), distance);
    }
}

fn main() {
    run_tests![
        test_previous_nodes_of_the_sample,
        test_the_way_through_the_sample,
        test_there_is_no_way,
        test_start_and_goal_are_the_same,
        test_a_direct_edge_that_is_a_detour,
        test_the_ways_are_as_long_as_the_distances,
    ];
}
