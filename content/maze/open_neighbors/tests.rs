#[track_caller]
fn check(text: &str, position: Position, expected: &[Position]) {
    let mut result = open_neighbors(&maze_of(text), position);
    // The order does not matter, so the test sorts the result.
    result.sort();
    let what = format!("open_neighbors(&maze, {position:?}), sorted by the test");
    check_equal(&what, result, expected.to_vec());
}

fn test_all_directions() {
    check("   \n   \n   ", (1, 1), &[(0, 1), (1, 0), (1, 2), (2, 1)]);
}

fn test_walls() {
    check(SAMPLE, (1, 1), &[(1, 2), (2, 1)]);
    check(SAMPLE, (3, 5), &[(2, 5), (3, 4), (4, 5)]);
}

fn test_start_and_goal_are_free() {
    check("SG", (0, 0), &[(0, 1)]);
    check("SG", (0, 1), &[(0, 0)]);
}

fn test_the_edge_of_the_map() {
    check("   \n   ", (0, 0), &[(0, 1), (1, 0)]);
    check("   \n   ", (1, 2), &[(0, 2), (1, 1)]);
}

fn test_a_closed_cell() {
    check("###\n#S#\n###", (1, 1), &[]);
}

fn main() {
    run_tests![
        test_all_directions,
        test_walls,
        test_start_and_goal_are_free,
        test_the_edge_of_the_map,
        test_a_closed_cell,
    ];
}
