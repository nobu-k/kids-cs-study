/// Returns the words of a line. Quotation marks keep words together.
fn split_line(line: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    //: bug
    // TODO: write your code here
    //: begin
    for letter in line.chars() {
        match letter {
            '"' => quoted = !quoted,
            ' ' if !quoted => words.push(String::new()),
            _ => words.last_mut().unwrap().push(letter),
        }
    }
    //: end
    words.retain(|word| !word.is_empty());
    words
}
