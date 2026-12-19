/// Returns the distance between two words that end with `letter_a` and `letter_b`. The
/// other parameters are the distances without both letters, without `letter_a`, and
/// without `letter_b`.
fn fewest_changes(
    letter_a: char,
    letter_b: char,
    diagonal: usize,
    above: usize,
    left: usize,
) -> usize {
    //: begin
    if letter_a == letter_b {
        return diagonal;
    }
    1 + diagonal.min(above).min(left)
    //: end
}
