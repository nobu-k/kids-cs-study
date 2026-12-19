/// Returns every `step`-th key with its position.
fn sparse_index<'a>(keys: &[&'a str], step: usize) -> Vec<(&'a str, usize)> {
    //: begin
    (0..keys.len())
        .step_by(step)
        .map(|position| (keys[position], position))
        .collect()
    //: end
}
