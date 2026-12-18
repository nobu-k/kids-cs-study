/// Splits a text at the spaces.
fn words(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}
