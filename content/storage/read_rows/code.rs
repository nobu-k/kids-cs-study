/// Returns the rows in the bytes, as pairs of number and name.
fn read_rows(data: &[u8]) -> Vec<(u32, String)> {
    let mut rows = Vec::new();
    let mut position = 0;
    while position < data.len() {
        //: bug
        // TODO: read one row, and move to the next one
        break;
        //: begin
        let number = u32::from_be_bytes(data[position..position + 4].try_into().unwrap());
        let start = position + 5;
        let end = start + data[position + 4] as usize;
        let name = String::from_utf8_lossy(&data[start..end]).to_string();
        rows.push((number, name));
        position = end;
        //: end
    }
    rows
}
