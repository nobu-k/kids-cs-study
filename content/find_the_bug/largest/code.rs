/// Returns the largest number. There is at least one.
fn largest(numbers: &[i64]) -> i64 {
    //: bug
    let mut result = 0;
    for &number in numbers {
        if number > result {
            result = number;
        }
    }
    result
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
