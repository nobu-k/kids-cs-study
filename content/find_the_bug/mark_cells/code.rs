/// Returns a grid of zeros, with a 1 in each of the `cells` (row, column).
fn mark_cells(rows: usize, columns: usize, cells: &[(usize, usize)]) -> Vec<Vec<u8>> {
    //: bug
    let grid = vec![vec![0; columns]; rows];
    for &(row, column) in cells {
        let mut line = grid[row].clone();
        line[column] = 1;
    }
    grid
    //: begin
    let mut grid = vec![vec![0; columns]; rows];
    for &(row, column) in cells {
        grid[row][column] = 1;
    }
    grid
    //: end
}
