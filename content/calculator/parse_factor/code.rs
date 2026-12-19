/// Takes a factor from the front of `words` and returns its tree.
fn parse_factor(words: &mut VecDeque<String>) -> Result<Expression, String> {
    //: begin
    let word = words.pop_front().ok_or("the input ends too early")?;
    if word.starts_with(|c: char| c.is_ascii_digit()) {
        let value = word
            .parse()
            .map_err(|_| format!("{word} is not a number"))?;
        return Ok(Expression::Number(value));
    }
    if word.starts_with(char::is_alphabetic) {
        return Ok(Expression::Name(word));
    }
    if word != "(" {
        return Err(format!("{word} is not expected here"));
    }
    let result = parse_sum(words)?;
    if words.pop_front().as_deref() != Some(")") {
        return Err("a ) is missing".to_owned());
    }
    Ok(result)
    //: end
}
