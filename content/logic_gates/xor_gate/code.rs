/// Returns 1 if exactly one input is 1.
fn xor_gate(a: Bit, b: Bit) -> Bit {
    //: begin
    and_gate(or_gate(a, b), nand(a, b))
    //: end
}
