/// Returns the value of an expression.
fn evaluate(expression: &Expression, state: &mut State) -> i64 {
    match expression {
        //: bug
        Expression::Number(value) => todo!("return the value"),
        Expression::Name(name) => todo!("look up the variable"),
        Expression::Operation(left, operator, right) => todo!("evaluate both sides"),
        //: begin
        Expression::Number(value) => *value,
        Expression::Name(name) => state.variables[name],
        Expression::Operation(left, operator, right) => {
            let left = evaluate(left, state);
            let right = evaluate(right, state);
            apply(operator, left, right)
        }
        //: end
        // This is for later.
        Expression::Call(name, arguments) => call(name, arguments, state),
    }
}
