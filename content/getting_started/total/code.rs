/// Returns the sum of the numbers.
fn total(numbers: &[i64]) -> i64 {
    //: begin
    let mut result = 0;
    for number in numbers {
        result += number;
    }
    result
    //: end
}
