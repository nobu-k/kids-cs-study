/// Returns how often each letter occurs in `text`.
fn count_letters(text: &str) -> HashMap<char, usize> {
    //: begin
    let mut counts = HashMap::new();
    for letter in text.chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }
    counts
    //: end
}
