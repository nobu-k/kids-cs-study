/// Uses a search from (0, 0) in a room with two rows and three columns.
#[track_caller]
fn check(goal: Position, expected: Option<&[Position]>) {
    let previous = HashMap::from([
        ((0, 0), None),
        ((0, 1), Some((0, 0))),
        ((1, 0), Some((0, 0))),
        ((0, 2), Some((0, 1))),
        ((1, 1), Some((0, 1))),
        ((1, 2), Some((0, 2))),
    ]);
    let what = format!("walk_back(&previous, {goal:?})");
    let path = walk_back(&previous, goal);
    check_equal(&what, path, expected.map(|path| path.to_vec()));
}

fn test_one_step() {
    check((1, 0), Some(&[(0, 0), (1, 0)]));
}

fn test_several_steps() {
    check((1, 1), Some(&[(0, 0), (0, 1), (1, 1)]));
    check((1, 2), Some(&[(0, 0), (0, 1), (0, 2), (1, 2)]));
}

fn test_the_start_is_the_goal() {
    check((0, 0), Some(&[(0, 0)]));
}

fn test_the_goal_has_not_been_found() {
    check((5, 5), None);
}

fn main() {
    run_tests![
        test_one_step,
        test_several_steps,
        test_the_start_is_the_goal,
        test_the_goal_has_not_been_found,
    ];
}
