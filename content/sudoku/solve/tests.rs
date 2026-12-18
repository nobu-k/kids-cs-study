#[track_caller]
fn check(mut grid: Grid, solved: bool, expected: Grid) {
    let result = solve(&mut grid, first_empty);
    check_equal("solve(&mut grid, first_empty)", result, solved);
    check_equal("the grid afterwards", grid, expected);
}

fn test_a_solved_puzzle() {
    check(grid_of(SAMPLE_SOLUTION), true, grid_of(SAMPLE_SOLUTION));
}

fn test_one_empty_cell() {
    let mut grid = grid_of(SAMPLE_SOLUTION);
    grid[4][4] = 0;
    check(grid, true, grid_of(SAMPLE_SOLUTION));
}

fn test_the_sample() {
    check(grid_of(SAMPLE), true, grid_of(SAMPLE_SOLUTION));
}

fn test_there_is_no_solution() {
    // The 1 in the first row breaks no rule, but no solution has it there.
    let mut grid = grid_of(SAMPLE);
    grid[0][2] = 1;
    check(grid, false, grid);
}

fn test_it_uses_choose_cell() {
    // Reports that there is no empty cell, so there is nothing to do.
    fn nothing(_: &Grid) -> Option<(usize, usize)> {
        None
    }
    let mut grid = grid_of(SAMPLE);
    check_equal("solve(&mut grid, nothing)", solve(&mut grid, nothing), true);
    check_equal("the grid afterwards", grid, grid_of(SAMPLE));
}

fn main() {
    run_tests![
        test_a_solved_puzzle,
        test_one_empty_cell,
        test_the_sample,
        test_there_is_no_solution,
        test_it_uses_choose_cell,
    ];
}
