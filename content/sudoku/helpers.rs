/// The puzzle from the description of parse_sudoku.
const SAMPLE: &str = "\
53..7....
6..195...
.98....6.
8...6...3
4..8.3..1
7...2...6
.6....28.
...419..5
....8..79";

const SAMPLE_SOLUTION: &str = "\
534678912
672195348
198342567
859761423
426853791
713924856
961537284
287419635
345286179";

/// Creates a grid for the tests.
fn grid_of(text: &str) -> Grid {
    let mut grid = [[0; 9]; 9];
    for (i, character) in text.chars().filter(|c| *c != '\n').enumerate() {
        grid[i / 9][i % 9] = character.to_digit(10).unwrap_or(0) as u8;
    }
    grid
}
