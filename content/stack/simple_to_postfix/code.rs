/// Returns how strongly an operator binds its operands.
fn precedence(word: &str) -> u32 {
    match word {
        "(" => 0,
        "+" | "-" => 1,
        "*" => 2,
        _ => panic!("{word} is not an operator"),
    }
}

/// Translates an expression without brackets into postfix notation. Each word is a
/// number or one of the operators +, - and *.
fn simple_to_postfix<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut result: Vec<&str> = Vec::new();
    let mut waiting: Stack<&str> = Stack::new();
    //: begin
    for &word in words {
        match word {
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
