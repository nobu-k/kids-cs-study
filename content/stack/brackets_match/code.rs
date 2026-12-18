/// Returns whether every bracket in `text` is closed by a matching one. The
/// brackets are (), [] and {}. All other characters are ignored.
fn brackets_match(text: &str) -> bool {
    //: begin
    let mut expected = Stack::new();
    for character in text.chars() {
        match character {
            '(' => expected.push(')'),
            '[' => expected.push(']'),
            '{' => expected.push('}'),
            ')' | ']' | '}' => {
                if expected.pop() != Some(character) {
                    return false;
                }
            }
            _ => {}
        }
    }
    expected.len() == 0
    //: end
}
