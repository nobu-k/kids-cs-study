/// Returns the first position whose number is not smaller than `wanted`.
///
/// The slice is sorted. If all numbers are smaller, the result is its length.
fn first_at_least(numbers: &[i64], wanted: i64) -> usize {
    //: begin
    let mut low = 0;
    let mut high = numbers.len();
    while low < high {
        let middle = (low + high) / 2;
        if numbers[middle] < wanted {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
    //: end
}
