/// Returns a sorted vector with the same numbers.
fn merge_sort(numbers: &[u64]) -> Vec<u64> {
    //: begin
    if numbers.len() < 2 {
        return numbers.to_vec();
    }
    let (left, right) = numbers.split_at(numbers.len() / 2);
    merge(&merge_sort(left), &merge_sort(right))
    //: end
}
