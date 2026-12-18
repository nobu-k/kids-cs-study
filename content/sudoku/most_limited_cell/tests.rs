fn test_one_cell_has_fewer_candidates() {
    // 8 and 9 are possible in the last two cells of the first row.
    // But the last column has an 8 already.
    let mut grid = [[0; 9]; 9];
    grid[0] = [1, 2, 3, 4, 5, 6, 7, 0, 0];
    grid[5][8] = 8;
    check_equal(
        "most_limited_cell(&grid)",
        most_limited_cell(&grid),
        Some((0, 8)),
    );
}

fn test_a_cell_without_candidates() {
    let mut grid = [[0; 9]; 9];
    grid[0] = [0, 0, 1, 2, 3, 4, 5, 6, 7];
    grid[4][1] = 8;
    grid[5][0] = 9;
    grid[8][1] = 9;
    check_equal(
        "most_limited_cell(&grid)",
        most_limited_cell(&grid),
        Some((0, 1)),
    );
}

fn test_the_sample() {
    let grid = grid_of(SAMPLE);
    let (row, column) = most_limited_cell(&grid).expect("there are empty cells");
    let what = format!("the digit at {:?}", (row, column));
    check_equal(&what, grid[row][column], 0);
    let what = format!("the number of candidates at {:?}", (row, column));
    check_equal(&what, candidates(&grid, row, column).len(), 1);
}

fn test_no_empty_cell() {
    let result = most_limited_cell(&grid_of(SAMPLE_SOLUTION));
    check_equal("most_limited_cell(&solved)", result, None);
}

fn main() {
    run_tests![
        test_one_cell_has_fewer_candidates,
        test_a_cell_without_candidates,
        test_the_sample,
        test_no_empty_cell,
    ];
}
