/// Returns the value of e.g. 3 + 4.
fn calculate(left: i64, operator: &str, right: i64) -> i64 {
    match operator {
        "+" => left + right,
        "-" => left - right,
        _ => left * right,
    }
}

/// Returns the value of an expression in postfix notation. Each word is a number
/// or one of the operators +, - and *.
fn evaluate_postfix(words: &[&str]) -> i64 {
    //: begin
    let mut numbers = Stack::new();
    for word in words {
        if ["+", "-", "*"].contains(word) {
            let right = numbers.pop().unwrap();
            let left = numbers.pop().unwrap();
            numbers.push(calculate(left, word, right));
        } else {
            numbers.push(word.parse().unwrap());
        }
    }
    numbers.pop().unwrap()
    //: end
}
