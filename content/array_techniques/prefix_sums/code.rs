/// Returns the sums of the first 0, 1, 2, ... numbers, up to the sum of all.
fn prefix_sums(numbers: &[i64]) -> Vec<i64> {
    //: begin
    let mut sum = 0;
    let mut result = vec![0];
    for number in numbers {
        sum += number;
        result.push(sum);
    }
    result
    //: end
}
