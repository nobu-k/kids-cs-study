/// Returns how well a text fits. Each pair is (times, found_in) of a word.
fn score(word_counts: &[(u32, u32)], texts: u32) -> f64 {
    //: begin
    let mut total = 0.0;
    for &(times, found_in) in word_counts {
        let weight = (texts as f64 / found_in as f64).log2();
        total += times as f64 * weight;
    }
    total
    //: end
}
