/// Returns the opposite of `a`.
fn not_gate(a: Bit) -> Bit {
    //: begin
    nand(a, a)
    //: end
}
