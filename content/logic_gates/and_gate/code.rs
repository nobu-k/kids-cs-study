/// Returns 1 if both inputs are 1.
fn and_gate(a: Bit, b: Bit) -> Bit {
    //: begin
    not_gate(nand(a, b))
    //: end
}
