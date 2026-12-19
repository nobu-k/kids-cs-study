/// Returns `a` if `select` is 0, and `b` if it is 1.
fn choose(a: Bit, b: Bit, select: Bit) -> Bit {
    //: begin
    or_gate(and_gate(a, not_gate(select)), and_gate(b, select))
    //: end
}
