/// Returns whether the text consists of words of the list.
fn can_be_split(text: &str, words: &[&str]) -> bool {
    //: begin
    // For each position, whether the text in front of it can be split.
    let mut possible = vec![false; text.len() + 1];
    possible[0] = true;
    for end in 1..=text.len() {
        for word in words {
            if text[..end].ends_with(word) && possible[end - word.len()] {
                possible[end] = true;
            }
        }
    }
    possible[text.len()]
    //: end
}
