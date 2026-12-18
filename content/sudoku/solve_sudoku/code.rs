/// Returns the solution of the puzzle as text, or `None` if there is none.
fn solve_sudoku(text: &str) -> Option<String> {
    //: begin
    let mut grid = parse_sudoku(text);
    if !solve(&mut grid, most_limited_cell) {
        return None;
    }
    let lines = grid.map(|row| row.map(|digit| digit.to_string()).concat());
    Some(lines.join("\n"))
    //: end
}
