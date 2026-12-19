/// Takes a sum from the front of `words` and returns its tree.
fn parse_sum(words: &mut VecDeque<String>) -> Result<Expression, String> {
    //: begin
    let mut result = parse_product(words)?;
    while let Some(operator) = words.front().and_then(|word| word.chars().next()) {
        if operator != '+' && operator != '-' {
            break;
        }
        words.pop_front();
        let right = parse_product(words)?;
        result = Expression::Operation(Box::new(result), operator, Box::new(right));
    }
    Ok(result)
    //: end
}
