/// Returns 1 if at least one input is 1.
fn or_gate(a: Bit, b: Bit) -> Bit {
    //: begin
    nand(not_gate(a), not_gate(b))
    //: end
}
