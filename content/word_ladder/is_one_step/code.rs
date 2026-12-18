/// Returns whether the words have the same length and differ in exactly one letter.
fn is_one_step(a: &str, b: &str) -> bool {
    //: begin
    if a.len() != b.len() {
        return false;
    }
    let pairs = a.chars().zip(b.chars());
    pairs.filter(|(x, y)| x != y).count() == 1
    //: end
}
