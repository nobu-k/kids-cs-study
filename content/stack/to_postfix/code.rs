/// Translates an expression into postfix notation. Each word is a number, one of
/// the operators +, - and *, or a bracket ( or ).
fn to_postfix<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut result: Vec<&str> = Vec::new();
    let mut waiting: Stack<&str> = Stack::new();
    for &word in words {
        match word {
            //: bug
            // TODO: add the two cases for brackets
            //: begin
            "(" => waiting.push(word),
            ")" => {
                while let Some(operator) = waiting.pop()
                    && operator != "("
                {
                    result.push(operator);
                }
            }
            //: end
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
}
