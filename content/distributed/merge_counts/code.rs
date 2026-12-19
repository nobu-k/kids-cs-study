/// Returns everything that both computers know about the counts.
fn merge_counts(first: &[u32], second: &[u32]) -> Vec<u32> {
    //: begin
    first.iter().zip(second).map(|(a, b)| *a.max(b)).collect()
    //: end
}
