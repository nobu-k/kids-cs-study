#[track_caller]
fn check(row: usize, column: usize, expected: &[u8]) {
    let result = candidates(&grid_of(SAMPLE), row, column);
    let what = format!("candidates(&sample, {row}, {column})");
    check_equal(&what, result, expected.to_vec());
}

fn test_several_candidates() {
    check(0, 2, &[1, 2, 4]);
    check(8, 0, &[1, 2, 3]);
}

fn test_only_one_candidate() {
    check(4, 4, &[5]);
}

fn test_no_candidates() {
    let mut grid = [[0; 9]; 9];
    grid[0] = [1, 2, 3, 4, 5, 6, 7, 8, 0];
    grid[4][8] = 9;
    let what = "the candidates for the last cell of the row";
    check_equal(what, candidates(&grid, 0, 8), vec![]);
}

fn test_an_empty_grid() {
    let grid = [[0; 9]; 9];
    let expected = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
    check_equal(
        "candidates(&empty, 3, 3)",
        candidates(&grid, 3, 3),
        expected,
    );
}

fn main() {
    run_tests![
        test_several_candidates,
        test_only_one_candidate,
        test_no_candidates,
        test_an_empty_grid,
    ];
}
