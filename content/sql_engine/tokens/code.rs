/// Returns the words, signs and texts of a query.
fn tokens(query: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = query.trim();
    while let Some(first) = rest.chars().next() {
        //: bug
        let length = rest.len();
        //: begin
        let length = if first == '\'' {
            rest[1..].find('\'').unwrap() + 2
        } else if is_word(first) {
            rest.find(|letter| !is_word(letter)).unwrap_or(rest.len())
        } else {
            1
        };
        //: end
        pieces.push(&rest[..length]);
        rest = rest[length..].trim();
    }
    pieces
}
