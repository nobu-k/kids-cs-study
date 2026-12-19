/// Returns the numbers, names and signs of `text` as a list of texts.
fn split_words(text: &str) -> VecDeque<String> {
    //: begin
    let mut words = VecDeque::new();
    let mut letters = text.chars().peekable();
    while let Some(first) = letters.next() {
        let mut word = String::from(first);
        if first.is_ascii_digit() {
            while let Some(next) = letters.next_if(|c| c.is_ascii_digit() || *c == '.') {
                word.push(next);
            }
        } else if first.is_alphabetic() {
            while let Some(next) = letters.next_if(|c| c.is_alphabetic()) {
                word.push(next);
            }
        }
        if first != ' ' {
            words.push_back(word);
        }
    }
    words
    //: end
}
