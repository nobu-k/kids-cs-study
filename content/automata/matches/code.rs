/// Returns whether the text matches a pattern with letters, dots and stars.
fn matches(pattern: &[u8], text: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    let fits = !text.is_empty() && (pattern[0] == b'.' || pattern[0] == text[0]);
    //: begin
    if pattern.get(1) == Some(&b'*') {
        return matches(&pattern[2..], text) || (fits && matches(pattern, &text[1..]));
    }
    fits && matches(&pattern[1..], &text[1..])
    //: end
}
