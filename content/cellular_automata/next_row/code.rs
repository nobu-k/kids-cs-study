/// Returns the row below this one.
fn next_row(rule: u8, row: &[u8]) -> Vec<u8> {
    //: begin
    let n = row.len();
    (0..n)
        .map(|i| next_cell(rule, row[(i + n - 1) % n], row[i], row[(i + 1) % n]))
        .collect()
    //: end
}
