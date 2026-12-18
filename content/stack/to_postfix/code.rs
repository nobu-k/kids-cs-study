/// Returns how strongly an operator binds its operands.
fn precedence(word: &str) -> u32 {
    match word {
        "(" => 0,
        "+" | "-" => 1,
        "*" => 2,
        _ => panic!("{word} is not an operator"),
    }
}

/// Translates an expression into postfix notation. Each word is a number, one of
/// the operators +, - and *, or a bracket ( or ).
fn to_postfix<'a>(words: &[&'a str]) -> Vec<&'a str> {
    //: begin
    let mut result = Vec::new();
    let mut waiting = Stack::new();
    for &word in words {
        match word {
            "(" => waiting.push(word),
            ")" => {
                while let Some(operator) = waiting.pop()
                    && operator != "("
                {
                    result.push(operator);
                }
            }
            "+" | "-" | "*" => {
                while let Some(operator) = waiting.peek()
                    && precedence(operator) >= precedence(word)
                {
                    result.push(waiting.pop().unwrap());
                }
                waiting.push(word);
            }
            _ => result.push(word),
        }
    }
    while let Some(operator) = waiting.pop() {
        result.push(operator);
    }
    result
    //: end
}
