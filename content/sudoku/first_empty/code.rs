/// Returns the position (row, column) of the first empty cell, if there is one.
fn first_empty(grid: &Grid) -> Option<(usize, usize)> {
    //: begin
    for (row, cells) in grid.iter().enumerate() {
        for (column, &digit) in cells.iter().enumerate() {
            if digit == 0 {
                return Some((row, column));
            }
        }
    }
    None
    //: end
}
