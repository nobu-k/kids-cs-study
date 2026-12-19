/// Returns the position behind the word that begins at `start`.
fn word_end(text: &[char], start: usize) -> usize {
    //: begin
    let mut end = start + 1;
    if text[start].is_ascii_digit() {
        while end < text.len() && (text[end].is_ascii_digit() || text[end] == '.') {
            end += 1;
        }
    } else if text[start].is_alphabetic() {
        while end < text.len() && text[end].is_alphabetic() {
            end += 1;
        }
    }
    end
    //: end
}
