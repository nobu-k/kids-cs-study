/// Returns a map with the list of the words that match each pattern.
fn build_index(words: &[&str]) -> Index {
    //: begin
    let mut index = Index::new();
    for word in words {
        for pattern in patterns(word) {
            index.entry(pattern).or_default().push(word.to_string());
        }
    }
    index
    //: end
}
