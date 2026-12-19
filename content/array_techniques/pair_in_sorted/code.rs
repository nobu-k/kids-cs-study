/// Returns the positions of two numbers with the sum `target`. The numbers are in
/// ascending order.
fn pair_in_sorted(numbers: &[i64], target: i64) -> Option<(usize, usize)> {
    //: begin
    let mut low = 0;
    let mut high = numbers.len().saturating_sub(1);
    while low < high {
        let total = numbers[low] + numbers[high];
        if total == target {
            return Some((low, high));
        }
        if total < target {
            low += 1;
        } else {
            high -= 1;
        }
    }
    None
    //: end
}
