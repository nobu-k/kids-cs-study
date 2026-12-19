/// Returns the number or the text that a token stands for.
fn read_value(token: &str) -> Value {
    //: begin
    match token.strip_prefix('\'') {
        Some(rest) => text(&rest[..rest.len() - 1]),
        None => Number(token.parse().unwrap()),
    }
    //: end
}
