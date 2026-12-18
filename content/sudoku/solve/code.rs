/// Fills the empty cells of `grid` and returns true. `choose_cell` is a function
/// that returns an empty cell of a grid, if there is one. Returns false if there is
/// no solution. Then the grid has not changed.
fn solve(grid: &mut Grid, choose_cell: fn(&Grid) -> Option<(usize, usize)>) -> bool {
    //: begin
    let Some((row, column)) = choose_cell(grid) else {
        return true;
    };
    for digit in candidates(grid, row, column) {
        grid[row][column] = digit;
        if solve(grid, choose_cell) {
            return true;
        }
    }
    grid[row][column] = 0;
    false
    //: end
}
