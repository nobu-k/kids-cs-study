/// Returns the number of groups.
fn count_groups(parents: &[usize]) -> usize {
    //: begin
    (0..parents.len())
        .filter(|&element| parents[element] == element)
        .count()
    //: end
}
