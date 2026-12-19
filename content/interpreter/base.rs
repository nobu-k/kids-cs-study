//: include ../shared/settings.rs

//: include ../shared/language.rs
//: baseline State: the variables, the functions, and the output of a running program
/// What a program knows while it is running.
#[derive(Default)]
struct State {
    /// The value of each variable.
    variables: HashMap<Text, i64>,
    /// The parameters and the body of each function.
    functions: HashMap<Text, (Vec<Text>, Block)>,
    /// What has been printed.
    output: Vec<i64>,
}

//: provided run(text) and run_block(block, state)
/// Runs a program, and returns what it has printed.
fn run(text: Text) -> Vec<i64> {
    let mut state = State::default();
    run_block(&parse(text), &mut state);
    state.output
}

/// Executes one statement after the other.
fn run_block(block: &Block, state: &mut State) {
    for statement in block {
        execute(statement, state);
    }
}

//: sections
