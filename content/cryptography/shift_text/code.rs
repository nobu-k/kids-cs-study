/// Moves all letters from a to z by `shift` places in the alphabet.
fn shift_text(text: &str, shift: u8) -> String {
    //: begin
    let shifted = text.chars().map(|letter| match letter {
        'a'..='z' => (b'a' + (letter as u8 - b'a' + shift) % 26) as char,
        _ => letter,
    });
    shifted.collect()
    //: end
}
