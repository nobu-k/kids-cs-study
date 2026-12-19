/// Returns the tree of all words. No word may be left over.
fn parse_all(words: &mut VecDeque<String>) -> Result<Expression, String> {
    //: begin
    let result = parse_sum(words)?;
    match words.front() {
        Some(word) => Err(format!("{word} is not expected here")),
        None => Ok(result),
    }
    //: end
}
