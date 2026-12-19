/// The next state for each state and character.
type Table = HashMap<(&'static str, char), &'static str>;

/// Returns whether the automaton says yes to the text.
fn accepts(table: &Table, start: &'static str, accepting: &[&str], text: &str) -> bool {
    //: begin
    let mut state = start;
    for character in text.chars() {
        state = table[&(state, character)];
    }
    accepting.contains(&state)
    //: end
}
