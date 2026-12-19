/// Returns the numbers, names and signs of `text` as a list of texts.
fn split_words(text: &str) -> VecDeque<String> {
    let letters: Vec<char> = text.chars().collect();
    //: begin
    let mut words = VecDeque::new();
    let mut start = 0;
    while start < letters.len() {
        let end = word_end(&letters, start);
        if letters[start] != ' ' {
            words.push_back(letters[start..end].iter().collect());
        }
        start = end;
    }
    words
    //: end
}
