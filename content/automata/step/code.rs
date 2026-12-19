/// A Turing machine.
struct Machine {
    state: char,
    position: i32,
    /// The symbol at each position. An empty cell contains '_'.
    tape: HashMap<i32, char>,
}

impl Machine {
    /// Writes the text on the tape, beginning at position 0.
    fn new(state: char, text: &str) -> Self {
        Machine {
            state,
            position: 0,
            tape: (0..).zip(text.chars()).collect(),
        }
    }
}

/// For a state and a symbol: what to write, where to go, and the next state.
type Rules = HashMap<(char, char), (char, i32, char)>;

/// Executes one step. Returns false if there is no rule for it.
fn step(machine: &mut Machine, rules: &Rules) -> bool {
    //: begin
    let symbol = *machine.tape.get(&machine.position).unwrap_or(&'_');
    let Some(&(written, direction, state)) = rules.get(&(machine.state, symbol)) else {
        return false;
    };
    machine.tape.insert(machine.position, written);
    machine.position += direction;
    machine.state = state;
    true
    //: end
}
