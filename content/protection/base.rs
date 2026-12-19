//: include ../shared/settings.rs

//: provided digest: a simple hash of a text
/// Returns a number that belongs to the text. Real systems use a slow function.
fn digest(text: &str) -> u64 {
    let mut number = 5381;
    for letter in text.chars() {
        number = (number * 33 + letter as u64) % 4294967296;
    }
    number
}

//: sections
