/// Takes a factor from the front of `words` and returns its tree.
fn parse_factor(words: &mut VecDeque<String>) -> Result<Expression, String> {
    //: begin
    let word = words.pop_front().ok_or("the input ends too early")?;
    if word != "(" {
        return parse_value(&word);
    }
    let result = parse_sum(words)?;
    if words.pop_front().as_deref() != Some(")") {
        return Err("a ) is missing".to_owned());
    }
    Ok(result)
    //: end
}
