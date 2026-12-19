/// Returns the three best words for a wrong `word`. `ranks` contains the rank of each word.
fn suggest(word: &str, root: &Node, ranks: &HashMap<&str, usize>) -> Vec<String> {
    //: begin
    let mut similar = similar_words(word, root, 2);
    similar.sort_by_key(|(distance, suggestion)| (*distance, ranks[suggestion.as_str()]));
    similar
        .into_iter()
        .take(3)
        .map(|(_, suggestion)| suggestion)
        .collect()
    //: end
}
