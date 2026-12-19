const SOLUTION: &str = "\
417369825
632158947
958724316
825437169
791586432
346912758
289643571
573291684
164875293";

/// A hard puzzle with this solution.
const PUZZLE: &str = "\
4.....8.5
.3.......
...7.....
.2.....6.
....8.4..
....1....
...6.3.7.
5..2.....
1.4......";

/// Returns the solution without its last digits: `empty` of them are missing. The
/// digits that are given in the puzzle are always there.
fn make_puzzle(empty: usize) -> Grid {
    let mut grid = parse_sudoku(SOLUTION);
    let puzzle = parse_sudoku(PUZZLE);
    let cells = (0..81).rev().map(|cell| (cell / 9, cell % 9));
    let missing = cells.filter(|&(row, column)| puzzle[row][column] == 0);
    for (row, column) in missing.take(empty) {
        grid[row][column] = 0;
    }
    grid
}

fn with_first_empty(empty: usize) -> std::time::Duration {
    let mut grid = make_puzzle(empty);
    time_of(|| solve(&mut grid, first_empty))
}

fn with_most_limited_cell(empty: usize) -> std::time::Duration {
    let mut grid = make_puzzle(empty);
    time_of(|| solve(&mut grid, most_limited_cell))
}

fn measure_all() {
    println!("@bounded");
    measure(
        "Solving a puzzle with n empty cells",
        "n",
        &[35, 40, 45, 50, 55],
        &[
            ("first_empty", with_first_empty),
            ("most_limited_cell", with_most_limited_cell),
        ],
    );
}
