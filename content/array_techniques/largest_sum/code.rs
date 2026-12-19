/// Returns the largest sum of a contiguous part with at least one number.
fn largest_sum(numbers: &[i64]) -> i64 {
    //: begin
    let mut current = numbers[0];
    let mut largest = current;
    for &number in &numbers[1..] {
        current = number.max(current + number);
        largest = largest.max(current);
    }
    largest
    //: end
}
