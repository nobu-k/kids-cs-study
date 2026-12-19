/// Returns the first position of `wanted` in the slice, or `None` if it is not there.
fn linear_search(numbers: &[i64], wanted: i64) -> Option<usize> {
    //: begin
    for i in 0..numbers.len() {
        if numbers[i] == wanted {
            return Some(i);
        }
    }
    None
    //: end
}
