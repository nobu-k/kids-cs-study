const NAMES: [&str; 9] = [
    "stop",
    "set",
    "load",
    "store",
    "print",
    "add",
    "subtract",
    "jump",
    "jump_if_zero",
];

/// Returns an instruction as a single number. `number` is less than 100.
fn encode(name: &str, number: usize) -> usize {
    NAMES.iter().position(|&known| known == name).unwrap() * 100 + number
}

/// Returns the name and the number of an instruction.
fn decode(code: usize) -> Instruction<'static> {
    //: begin
    (NAMES[code / 100], code % 100)
    //: end
}
