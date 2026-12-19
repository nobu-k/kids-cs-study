/// Returns a position of `wanted` in the sorted slice, or `None` if it is not there.
fn binary_search(numbers: &[i64], wanted: i64) -> Option<usize> {
    //: begin
    let mut low = 0;
    let mut high = numbers.len();
    while low < high {
        let middle = (low + high) / 2;
        if numbers[middle] == wanted {
            return Some(middle);
        }
        if numbers[middle] < wanted {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    None
    //: end
}
