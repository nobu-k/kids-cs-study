#[track_caller]
fn check(width: usize, height: usize, opened: &[(usize, usize)], expected: &[&str]) {
    let what = format!("draw_maze({width}, {height}, &{opened:?}), line by line");
    let expected: Vec<String> = expected.iter().map(|line| line.to_string()).collect();
    check_equal(&what, draw_maze(width, height, opened), expected);
}

fn test_the_example() {
    check(
        3,
        2,
        &[(0, 1), (1, 4), (3, 4), (2, 5), (4, 5)],
        &["#######", "#S  # #", "### # #", "#    G#", "#######"],
    );
}

fn test_two_cells() {
    check(2, 1, &[(0, 1)], &["#####", "#S G#", "#####"]);
}

fn test_a_single_column() {
    check(1, 2, &[(0, 1)], &["###", "#S#", "# #", "#G#", "###"]);
}

fn test_all_walls_are_closed() {
    check(2, 2, &[], &["#####", "#S# #", "#####", "# #G#", "#####"]);
}

fn main() {
    run_tests![
        test_the_example,
        test_two_cells,
        test_a_single_column,
        test_all_walls_are_closed,
    ];
}
