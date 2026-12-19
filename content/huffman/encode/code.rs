/// Returns the codes of all letters in `text`, one after the other.
fn encode(text: &str, codes: &HashMap<char, String>) -> String {
    //: begin
    text.chars().map(|letter| codes[&letter].as_str()).collect()
    //: end
}
