/// Returns the digit and the new carry of a + b + carry.
fn add_three(a: Bit, b: Bit, carry: Bit) -> (Bit, Bit) {
    //: begin
    let (digit, first) = add_bits(a, b);
    let (digit, second) = add_bits(digit, carry);
    (digit, or_gate(first, second))
    //: end
}
