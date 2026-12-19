/// Returns the words of `text` that are not in `dictionary`, each of them once.
fn unknown_words(text: &str, dictionary: &HashSet<&str>) -> Vec<String> {
    //: begin
    let mut unknown = Vec::new();
    for word in words_of(text) {
        if !dictionary.contains(word.as_str()) && !unknown.contains(&word) {
            unknown.push(word);
        }
    }
    unknown
    //: end
}
