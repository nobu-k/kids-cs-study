/// Returns whether the text matches a pattern of letters and dots.
fn matches_simple(pattern: &[u8], text: &[u8]) -> bool {
    //: begin
    if pattern.is_empty() || text.is_empty() {
        return pattern == text;
    }
    if pattern[0] != b'.' && pattern[0] != text[0] {
        return false;
    }
    matches_simple(&pattern[1..], &text[1..])
    //: end
}
