/// Returns the digit and the carry of a + b.
fn add_bits(a: Bit, b: Bit) -> (Bit, Bit) {
    //: begin
    (xor_gate(a, b), and_gate(a, b))
    //: end
}
