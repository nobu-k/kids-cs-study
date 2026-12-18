#[track_caller]
fn check_grid(grid: &Grid, what: &str, row: usize, column: usize, expected: &[u8]) {
    let mut digits: Vec<u8> = digits_around(grid, row, column).into_iter().collect();
    digits.sort();
    let what = format!("digits_around(&grid, {row}, {column}) {what}, sorted by the test");
    check_equal(&what, digits, expected.to_vec());
}

/// Checks a grid that has only the given cells, written as (row, column, digit).
#[track_caller]
fn check(cells: &[(usize, usize, u8)], row: usize, column: usize, expected: &[u8]) {
    let mut grid = [[0; 9]; 9];
    for &(r, c, digit) in cells {
        grid[r][c] = digit;
    }
    let what = format!("with the cells (row, column, digit) {cells:?}");
    check_grid(&grid, &what, row, column, expected);
}

fn test_an_empty_grid() {
    check(&[], 4, 4, &[]);
}

fn test_the_row() {
    check(&[(4, 0, 7), (4, 8, 2)], 4, 4, &[2, 7]);
}

fn test_the_column() {
    check(&[(0, 4, 7), (8, 4, 2)], 4, 4, &[2, 7]);
}

fn test_the_box() {
    check(&[(3, 3, 7), (5, 5, 2)], 4, 4, &[2, 7]);
    check(&[(6, 6, 1), (7, 7, 2)], 8, 8, &[1, 2]);
    check(&[(2, 5, 9)], 0, 3, &[9]);
}

fn test_cells_that_do_not_matter() {
    check(&[(0, 0, 1), (2, 5, 2), (5, 6, 3), (6, 3, 4)], 4, 4, &[]);
}

fn test_the_sample() {
    let grid = grid_of(SAMPLE);
    check_grid(&grid, "of the sample", 0, 2, &[3, 5, 6, 7, 8, 9]);
    check_grid(&grid, "of the sample", 4, 4, &[1, 2, 3, 4, 6, 7, 8, 9]);
}

fn main() {
    run_tests![
        test_an_empty_grid,
        test_the_row,
        test_the_column,
        test_the_box,
        test_cells_that_do_not_matter,
        test_the_sample,
    ];
}
