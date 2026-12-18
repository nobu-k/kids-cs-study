/// Returns the position (row, column) of the empty cell with the fewest candidates,
/// or `None` if there is no empty cell.
fn most_limited_cell(grid: &Grid) -> Option<(usize, usize)> {
    //: begin
    let mut best = None;
    let mut fewest = 10;
    for row in 0..9 {
        for column in 0..9 {
            if grid[row][column] == 0 {
                let count = candidates(grid, row, column).len();
                if count < fewest {
                    best = Some((row, column));
                    fewest = count;
                }
            }
        }
    }
    best
    //: end
}
