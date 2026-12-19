/// Returns a sorted vector with all numbers of two sorted slices.
fn merge(left: &[u64], right: &[u64]) -> Vec<u64> {
    let mut result: Vec<u64> = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    //: begin
    while i < left.len() && j < right.len() {
        if right[j] < left[i] {
            result.push(right[j]);
            j += 1;
        } else {
            result.push(left[i]);
            i += 1;
        }
    }
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);
    result
    //: end
}
