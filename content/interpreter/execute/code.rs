/// Executes a single statement.
fn execute(statement: &Statement, state: &mut State) {
    match statement {
        //: bug
        Statement::Set(name, value) => todo!("change the variable"),
        Statement::Print(value) => todo!("add the value to the output"),
        //: begin
        Statement::Set(name, value) => {
            let value = evaluate(value, state);
            state.variables.insert(name, value);
        }
        Statement::Print(value) => {
            let value = evaluate(value, state);
            state.output.push(value);
        }
        //: end
        Statement::If(condition, then, otherwise) => run_if(condition, then, otherwise, state),
        Statement::While(condition, body) => run_while(condition, body, state),
        Statement::Function(name, parameters, body) => {
            let function = (parameters.clone(), body.clone());
            state.functions.insert(name, function);
        }
    }
}
