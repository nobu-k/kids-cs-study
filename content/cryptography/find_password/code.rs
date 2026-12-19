/// Returns a number that depends on every character. (Only a toy!)
fn fingerprint(text: &str) -> u64 {
    let mut number: u64 = 14695981039346656037;
    for byte in text.bytes() {
        number = (number ^ byte as u64).wrapping_mul(1099511628211);
        number ^= number >> 29;
    }
    number
}

/// Returns the word with this fingerprint, or `None`.
fn find_password<'a>(stolen: u64, words: &[&'a str]) -> Option<&'a str> {
    //: begin
    words
        .iter()
        .copied()
        .find(|word| fingerprint(word) == stolen)
    //: end
}
