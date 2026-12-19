const ENDINGS: [&str; 4] = ["ing", "ed", "es", "s"];

/// Returns the word without its ending.
fn stem(word: &str) -> &str {
    //: begin
    for ending in ENDINGS {
        if let Some(rest) = word.strip_suffix(ending)
            && rest.len() >= 3
        {
            return rest;
        }
    }
    word
    //: end
}
