#[track_caller]
fn check(grid: Grid, expected: Option<(usize, usize)>) {
    check_equal("first_empty(&grid)", first_empty(&grid), expected);
}

fn test_the_sample() {
    check(grid_of(SAMPLE), Some((0, 2)));
}

fn test_an_empty_grid() {
    check([[0; 9]; 9], Some((0, 0)));
}

fn test_no_empty_cell() {
    check(grid_of(SAMPLE_SOLUTION), None);
}

fn test_the_last_cells() {
    let mut grid = grid_of(SAMPLE_SOLUTION);
    grid[8][8] = 0;
    check(grid, Some((8, 8)));
    grid[7][8] = 0;
    check(grid, Some((7, 8)));
}

fn main() {
    run_tests![
        test_the_sample,
        test_an_empty_grid,
        test_no_empty_cell,
        test_the_last_cells,
    ];
}
