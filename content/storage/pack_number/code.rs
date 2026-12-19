/// Returns the bytes of a number, with as few bytes as necessary.
fn pack_number(mut number: u64) -> Vec<u8> {
    let mut packed = Vec::new();
    //: bug
    // TODO: split the number into bytes
    //: begin
    while number >= 128 {
        packed.push((number % 128 + 128) as u8);
        number /= 128;
    }
    packed.push(number as u8);
    //: end
    packed
}
