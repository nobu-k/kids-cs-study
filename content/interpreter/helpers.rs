/// Creates the state of a running program with these variables.
fn state_with(variables: &[(Text, i64)]) -> State {
    State {
        variables: variables.iter().copied().collect(),
        ..State::default()
    }
}

/// Returns the tree of an expression: the text is "print" and the expression.
fn parse_one(text: Text) -> Expression {
    match parse(text).pop() {
        Some(Statement::Print(expression)) => expression,
        _ => panic!("print and an expression are expected"),
    }
}
