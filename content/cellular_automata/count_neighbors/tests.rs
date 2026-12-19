#[track_caller]
fn check(row: usize, column: usize, expected: u8) {
    let grid = grid_of(&["#...", "##..", "....", ".#.#"]);
    let what = format!("count_neighbors(&grid, {row}, {column})");
    check_equal(&what, count_neighbors(&grid, row, column), expected);
}

fn test_in_the_middle() {
    check(1, 1, 2);
    check(2, 1, 3);
}

fn test_the_cell_itself_does_not_count() {
    check(1, 0, 2);
}

fn test_at_the_edges() {
    check(0, 0, 4);
    check(3, 3, 1);
}

fn main() {
    run_tests![
        test_in_the_middle,
        test_the_cell_itself_does_not_count,
        test_at_the_edges,
    ];
}
