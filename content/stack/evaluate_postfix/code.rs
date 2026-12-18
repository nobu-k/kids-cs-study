/// Returns the value of an expression in postfix notation. Each word is a number
/// or one of the operators +, - and *.
fn evaluate_postfix(words: &[&str]) -> i64 {
    //: begin
    let mut numbers = Stack::new();
    for word in words {
        if ["+", "-", "*"].contains(word) {
            let right: i64 = numbers.pop().unwrap();
            let left: i64 = numbers.pop().unwrap();
            numbers.push(match *word {
                "+" => left + right,
                "-" => left - right,
                _ => left * right,
            });
        } else {
            numbers.push(word.parse().unwrap());
        }
    }
    numbers.pop().unwrap()
    //: end
}
