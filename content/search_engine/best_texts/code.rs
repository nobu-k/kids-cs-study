/// Returns the numbers of the texts with the greatest scores, best first.
fn best_texts(scores: &[u32], count: usize) -> Vec<usize> {
    //: begin
    let mut found: Vec<usize> = (0..scores.len()).filter(|&i| scores[i] > 0).collect();
    found.sort_by_key(|&number| (Reverse(scores[number]), number));
    found.truncate(count);
    found
    //: end
}
