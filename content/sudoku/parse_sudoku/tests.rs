fn test_digits() {
    let grid = parse_sudoku(SAMPLE);
    check_equal("grid[0][0]", grid[0][0], 5);
    check_equal("grid[1][3]", grid[1][3], 1);
    check_equal("grid[8][7]", grid[8][7], 7);
}

fn test_empty_cells() {
    let grid = parse_sudoku(SAMPLE);
    check_equal("grid[0][2]", grid[0][2], 0);
    check_equal("grid[8][0]", grid[8][0], 0);
}

fn test_the_whole_puzzle() {
    check_equal(
        "parse_sudoku(sample)",
        parse_sudoku(SAMPLE),
        grid_of(SAMPLE),
    );
}

fn main() {
    run_tests![test_digits, test_empty_cells, test_the_whole_puzzle,];
}
