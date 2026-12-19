/// Returns for each position a word that ends there, if there is one. The text in
/// front of this word can be split, too.
fn last_words<'a>(text: &str, words: &[&'a str]) -> Vec<Option<&'a str>> {
    let mut result = vec![None; text.len() + 1];
    result[0] = Some("");
    for end in 1..=text.len() {
        for &word in words {
            if text[..end].ends_with(word) && result[end - word.len()].is_some() {
                result[end] = Some(word);
            }
        }
    }
    result
}

/// Returns the text with spaces between its words, if that is possible.
fn add_spaces(text: &str, words: &[&str]) -> Option<String> {
    let last_word = last_words(text, words);
    //: begin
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
