/// Returns the cell below these three cells.
fn next_cell(rule: u8, left: u8, middle: u8, right: u8) -> u8 {
    //: begin
    let case = 4 * left + 2 * middle + right;
    rule >> case & 1
    //: end
}
