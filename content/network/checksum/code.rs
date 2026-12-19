/// Returns the sum of the bytes, as a single byte.
fn checksum(message: &[u8]) -> u8 {
    //: begin
    let sum: u32 = message.iter().map(|&byte| byte as u32).sum();
    (sum % 256) as u8
    //: end
}
