/// Returns the suggestions for each word that is not in the dictionary `ranks`.
fn check_text(
    text: &str,
    root: &Node,
    ranks: &HashMap<&str, usize>,
) -> HashMap<String, Vec<String>> {
    let dictionary: HashSet<&str> = ranks.keys().copied().collect();
    //: begin
    let mut result = HashMap::new();
    for word in unknown_words(text, &dictionary) {
        let suggestions = suggest(&word, root, ranks);
        result.insert(word, suggestions);
    }
    result
    //: end
}
