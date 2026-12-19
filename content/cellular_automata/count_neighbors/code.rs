/// Returns the number of living cells around this one.
fn count_neighbors(grid: &[Vec<u8>], row: usize, column: usize) -> u8 {
    let (height, width) = (grid.len(), grid[0].len());
    //: begin
    let mut count = 0;
    for i in [height - 1, 0, 1] {
        for j in [width - 1, 0, 1] {
            if (i, j) != (0, 0) {
                count += grid[(row + i) % height][(column + j) % width];
            }
        }
    }
    count
    //: end
}
