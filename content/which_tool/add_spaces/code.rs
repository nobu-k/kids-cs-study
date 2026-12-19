/// Returns the text with spaces between its words, if that is possible.
fn add_spaces(text: &str, words: &[&str]) -> Option<String> {
    //: begin
    // For each position, a word that ends there, if the text in front of it can be split.
    let mut last_word = vec![None; text.len() + 1];
    last_word[0] = Some("");
    for end in 1..=text.len() {
        for &word in words {
            if text[..end].ends_with(word) && last_word[end - word.len()].is_some() {
                last_word[end] = Some(word);
            }
        }
    }

    let mut result = Vec::new();
    let mut end = text.len();
    while end > 0 {
        let word = last_word[end]?;
        result.push(word);
        end -= word.len();
    }
    result.reverse();
    Some(result.join(" "))
    //: end
}
