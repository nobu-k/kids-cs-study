/// Returns the bits that stand for the negative number.
fn negate(bits: &[Bit]) -> Vec<Bit> {
    //: begin
    let turned: Vec<Bit> = bits.iter().map(|&bit| not_gate(bit)).collect();
    add_numbers(&turned, &to_bits(1, bits.len()))
    //: end
}
