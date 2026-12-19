/// Returns the grid after one step.
fn next_generation(grid: &[Vec<u8>]) -> Vec<Vec<u8>> {
    //: begin
    let mut result = grid.to_vec();
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            let count = count_neighbors(grid, i, j);
            result[i][j] = (count == 3 || (count == 2 && grid[i][j] == 1)) as u8;
        }
    }
    result
    //: end
}
