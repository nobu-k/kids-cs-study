/// Returns `word` with a gap instead of the first letter, the second letter, ...
/// The word consists of the letters a to z.
fn patterns(word: &str) -> Vec<String> {
    //: begin
    let mut result = Vec::new();
    for i in 0..word.len() {
        result.push(format!("{}_{}", &word[..i], &word[i + 1..]));
    }
    result
    //: end
}
