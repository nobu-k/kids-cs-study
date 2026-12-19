/// Returns the Number or the Name for a single word.
fn parse_value(word: &str) -> Result<Expression, String> {
    //: begin
    if word.starts_with(|c: char| c.is_ascii_digit()) {
        let value = word
            .parse()
            .map_err(|_| format!("{word} is not a number"))?;
        Ok(Expression::Number(value))
    } else if word.starts_with(char::is_alphabetic) {
        Ok(Expression::Name(word.to_owned()))
    } else {
        Err(format!("{word} is not expected here"))
    }
    //: end
}
