#[track_caller]
fn check(graph: &Graph, start: usize, goal: usize, distance: Option<i64>, visited: &[usize]) {
    let what = format!("g.distance_to({start}, {goal})");
    let expected = (distance, visited.to_vec());
    check_equal(&what, graph.distance_to(start, goal), expected);
}

fn test_the_sample() {
    check(&sample(), 0, 1, Some(3), &[0, 2, 1]);
    check(&sample(), 0, 3, Some(8), &[0, 2, 1, 3]);
}

fn test_nodes_behind_the_goal_are_not_visited() {
    let g = graph_of(5, &[(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 4, 1)]);
    check(&g, 0, 2, Some(2), &[0, 1, 2]);
}

fn test_the_goal_cannot_be_reached() {
    check(&sample(), 1, 2, None, &[1, 3]);
}

fn test_start_and_goal_are_the_same() {
    check(&sample(), 2, 2, Some(0), &[2]);
}

fn test_many_roads() {
    let g = many_roads();
    for (goal, expected) in distances_by_trying(&g, 0).into_iter().enumerate() {
        let (distance, visited) = g.distance_to(0, goal);
        check_equal(
            &format!("the distance from 0 to {goal}"),
            distance,
            expected,
        );
        let what = format!("the last visited node on the way to {goal}");
        check_equal(&what, visited.last(), Some(&goal));
    }
}

fn main() {
    run_tests![
        test_the_sample,
        test_nodes_behind_the_goal_are_not_visited,
        test_the_goal_cannot_be_reached,
        test_start_and_goal_are_the_same,
        test_many_roads,
    ];
}
