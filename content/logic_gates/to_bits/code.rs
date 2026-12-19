/// Returns `count` bits of `number`, the last digit first.
fn to_bits(mut number: u32, count: usize) -> Vec<Bit> {
    //: begin
    let mut bits = Vec::new();
    for _ in 0..count {
        bits.push((number % 2) as Bit);
        number /= 2;
    }
    bits
    //: end
}
