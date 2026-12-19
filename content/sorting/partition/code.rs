/// Groups the positions from `low` up to, but not including, `high`.
///
/// Returns where the group of numbers that are equal to the pivot begins and ends.
fn partition(numbers: &mut [u64], low: usize, high: usize) -> (usize, usize) {
    let pivot = numbers[(low + high) / 2];
    let (mut start, mut i, mut end) = (low, low, high);
    //: begin
    while i < end {
        if numbers[i] < pivot {
            numbers.swap(i, start);
            start += 1;
            i += 1;
        } else if numbers[i] > pivot {
            end -= 1;
            numbers.swap(i, end);
        } else {
            i += 1;
        }
    }
    (start, end)
    //: end
}
