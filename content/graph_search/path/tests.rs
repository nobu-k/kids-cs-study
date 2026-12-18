#[track_caller]
fn check_path(graph: &Graph, start: usize, goal: usize, expected: &[usize]) {
    let what = format!("g.path({start}, {goal})");
    check_equal(&what, graph.path(start, goal), Some(expected.to_vec()));
}

fn test_a_way_with_several_steps() {
    let g = directed(4, &[(0, 1), (1, 2), (2, 3)]);
    check_path(&g, 0, 3, &[0, 1, 2, 3]);
    check_path(&g, 1, 2, &[1, 2]);
}

fn test_the_shortest_way() {
    check_path(&sample(), 0, 3, &[0, 1, 3]);
    check_path(&sample(), 0, 4, &[0, 1, 4]);
}

fn test_start_and_goal_are_the_same() {
    check_path(&sample(), 2, 2, &[2]);
}

fn test_there_is_no_way() {
    check_equal("g.path(3, 0)", sample().path(3, 0), None);
    check_equal("g.path(2, 1)", sample().path(2, 1), None);
}

fn test_a_way_in_both_directions() {
    let g = undirected(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
    check_path(&g, 0, 2, &[0, 1, 2]);
    check_path(&g, 2, 0, &[2, 1, 0]);
    check_path(&g, 0, 4, &[0, 5, 4]);
}

fn main() {
    run_tests![
        test_a_way_with_several_steps,
        test_the_shortest_way,
        test_start_and_goal_are_the_same,
        test_there_is_no_way,
        test_a_way_in_both_directions,
    ];
}
