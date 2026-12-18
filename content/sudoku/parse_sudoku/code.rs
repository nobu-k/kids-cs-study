/// Returns the rows of the puzzle, with 0 for an empty cell.
fn parse_sudoku(text: &str) -> Grid {
    //: begin
    let mut grid = [[0; 9]; 9];
    for (row, line) in text.lines().enumerate() {
        for (column, character) in line.chars().enumerate() {
            if let Some(digit) = character.to_digit(10) {
                grid[row][column] = digit as u8;
            }
        }
    }
    grid
    //: end
}
