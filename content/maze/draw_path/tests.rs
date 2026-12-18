#[track_caller]
fn check(text: &str, path: &[Position], expected: &str) {
    let drawn = draw_path(&maze_of(text), path);
    check_equal("the drawn way", drawn.as_str(), expected);
}

fn test_a_corridor() {
    check("S  G", &[(0, 0), (0, 1), (0, 2), (0, 3)], "S..G");
}

fn test_around_a_corner() {
    check("S #\n# G", &[(0, 0), (0, 1), (1, 1), (1, 2)], "S.#\n#.G");
}

fn test_start_next_to_the_goal() {
    check(" SG ", &[(0, 1), (0, 2)], " SG ");
}

fn test_the_sample() {
    let path = [
        (1, 1),
        (1, 2),
        (1, 3),
        (2, 3),
        (3, 3),
        (3, 4),
        (3, 5),
        (4, 5),
    ];
    let expected = "#######\n#S..# #\n# #.# #\n# #...#\n# ###G#\n#######";
    check(SAMPLE, &path, expected);
}

fn main() {
    run_tests![
        test_a_corridor,
        test_around_a_corner,
        test_start_next_to_the_goal,
        test_the_sample,
    ];
}
