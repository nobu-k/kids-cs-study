/// Returns whether a number occurs more than once.
fn has_duplicates(numbers: &[i64]) -> bool {
    //: begin
    for i in 0..numbers.len() {
        for j in i + 1..numbers.len() {
            if numbers[i] == numbers[j] {
                return true;
            }
        }
    }
    false
    //: end
}
