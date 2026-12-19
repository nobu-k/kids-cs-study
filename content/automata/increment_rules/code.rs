/// Runs a machine from the state 'a' until it stops. Returns the text on the tape.
fn run_machine(rules: &Rules, text: &str) -> String {
    let mut machine = Machine::new('a', text);
    for _ in 0..10000 {
        if !step(&mut machine, rules) {
            let mut cells: Vec<(i32, char)> = machine.tape.into_iter().collect();
            cells.sort();
            let text: String = cells.into_iter().map(|(_, symbol)| symbol).collect();
            return text.trim_matches('_').to_owned();
        }
    }
    "not stopped after 10000 steps".to_owned()
}

/// Returns the rules that add 1 to a binary number.
fn increment_rules() -> Rules {
    //: begin
    HashMap::from([
        (('a', '0'), ('0', 1, 'a')),
        (('a', '1'), ('1', 1, 'a')),
        (('a', '_'), ('_', -1, 'b')),
        (('b', '1'), ('0', -1, 'b')),
        (('b', '0'), ('1', -1, 'e')),
        (('b', '_'), ('1', -1, 'e')),
    ])
    //: end
}
