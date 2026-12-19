/// Returns the bytes of a row.
fn write_row(number: u32, name: &str) -> Vec<u8> {
    //: begin
    let mut bytes = number.to_be_bytes().to_vec();
    bytes.push(name.len() as u8);
    bytes.extend(name.as_bytes());
    bytes
    //: end
}
