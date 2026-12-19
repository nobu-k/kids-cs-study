/// Runs a function, and returns its result.
fn call(name: Text, arguments: &[Expression], state: &mut State) -> i64 {
    let (parameters, body) = state.functions[name].clone();
    let values: Vec<i64> = arguments
        .iter()
        .map(|argument| evaluate(argument, state))
        .collect();
    //: begin
    let inner = parameters.into_iter().zip(values).collect();
    let outer = std::mem::replace(&mut state.variables, inner);
    run_block(&body, state);
    let result = state.variables["result"];
    state.variables = outer;
    result
    //: end
}
