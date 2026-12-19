/// The possible next states for each state and character.
type WideTable = HashMap<(char, char), Vec<char>>;

/// Returns whether one of the possible ways ends in the accepting state.
fn accepts_any(table: &WideTable, start: char, accepting: char, text: &str) -> bool {
    let mut states = HashSet::from([start]);
    for character in text.chars() {
        states = next_states(table, &states, character);
    }
    states.contains(&accepting)
}

/// Returns all states that the character leads to.
fn next_states(table: &WideTable, states: &HashSet<char>, character: char) -> HashSet<char> {
    //: begin
    let mut result = HashSet::new();
    for &state in states {
        if let Some(next) = table.get(&(state, character)) {
            result.extend(next);
        }
    }
    result
    //: end
}
