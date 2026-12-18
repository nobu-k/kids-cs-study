/// Returns the set of the digits in the same row, column and box as an empty cell.
fn digits_around(grid: &Grid, row: usize, column: usize) -> HashSet<u8> {
    //: begin
    let (top, left) = (row / 3 * 3, column / 3 * 3);
    let mut digits = HashSet::new();
    for i in 0..9 {
        digits.insert(grid[row][i]);
        digits.insert(grid[i][column]);
        digits.insert(grid[top + i / 3][left + i % 3]);
    }
    digits.remove(&0);
    digits
    //: end
}
