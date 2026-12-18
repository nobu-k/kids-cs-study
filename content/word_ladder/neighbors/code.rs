/// Returns the words that differ from `word` in exactly one letter.
fn neighbors(index: &Index, word: &str) -> Vec<String> {
    //: begin
    let mut result = Vec::new();
    for pattern in patterns(word) {
        for other in index.get(&pattern).into_iter().flatten() {
            if other != word {
                result.push(other.clone());
            }
        }
    }
    result
    //: end
}
