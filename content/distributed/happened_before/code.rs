/// Returns whether the second event knows everything about the first one, and more.
fn happened_before(first: &[u32], second: &[u32]) -> bool {
    //: begin
    first != second && first.iter().zip(second).all(|(a, b)| a <= b)
    //: end
}
