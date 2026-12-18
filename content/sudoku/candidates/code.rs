/// Returns the digits that are possible in an empty cell, in ascending order.
fn candidates(grid: &Grid, row: usize, column: usize) -> Vec<u8> {
    //: begin
    let taken = digits_around(grid, row, column);
    (1..=9).filter(|digit| !taken.contains(digit)).collect()
    //: end
}
