/// Returns the sum of the numbers from position `low` up to, not including, `high`.
/// `prefix` contains the prefix sums of the numbers.
fn range_sum(prefix: &[i64], low: usize, high: usize) -> i64 {
    //: begin
    prefix[high] - prefix[low]
    //: end
}
