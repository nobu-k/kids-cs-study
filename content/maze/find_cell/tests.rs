#[track_caller]
fn check(text: &str, wanted: char, expected: Option<Position>) {
    let what = format!("find_cell(&maze, {wanted:?})");
    check_equal(&what, find_cell(&maze_of(text), wanted), expected);
}

fn test_find_the_start() {
    check(SAMPLE, 'S', Some((1, 1)));
}

fn test_find_the_goal() {
    check(SAMPLE, 'G', Some((4, 5)));
}

fn test_the_first_and_the_last_cell() {
    check("S  \n  G", 'S', Some((0, 0)));
    check("S  \n  G", 'G', Some((1, 2)));
}

fn test_the_character_is_missing() {
    check("S #", 'G', None);
}

fn main() {
    run_tests![
        test_find_the_start,
        test_find_the_goal,
        test_the_first_and_the_last_cell,
        test_the_character_is_missing,
    ];
}
