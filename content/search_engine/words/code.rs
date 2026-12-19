/// Returns the words of a text in small letters.
fn words(text: &str) -> Vec<String> {
    //: begin
    let text = text.to_lowercase();
    let parts = text.split(|c: char| !c.is_alphanumeric());
    parts
        .filter(|word| !word.is_empty())
        .map(String::from)
        .collect()
    //: end
}
