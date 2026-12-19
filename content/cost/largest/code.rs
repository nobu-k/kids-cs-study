/// Returns the largest of the numbers. There is at least one.
fn largest(numbers: &[i64]) -> i64 {
    //: begin
    let mut result = numbers[0];
    for &number in numbers {
        if number > result {
            result = number;
        }
    }
    result
    //: end
}
