/// Returns the shift that was probably used for this English text.
fn guess_shift(secret: &str) -> u8 {
    //: begin
    let count = |letter: &char| secret.matches(*letter).count();
    let most_frequent = ('a'..='z').max_by_key(count).unwrap();
    (most_frequent as u8 + 26 - b'e') % 26
    //: end
}
