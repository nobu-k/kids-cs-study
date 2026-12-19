/// Returns the value of `expression`. `variables` contains the values of the names.
fn evaluate(expression: &Expression, variables: &HashMap<String, f64>) -> Result<f64, String> {
    //: begin
    match expression {
        Expression::Number(value) => Ok(*value),
        Expression::Name(name) => variables
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown name {name}")),
        Expression::Operation(left, operator, right) => {
            let left = evaluate(left, variables)?;
            let right = evaluate(right, variables)?;
            Ok(match operator {
                '+' => left + right,
                '-' => left - right,
                '*' => left * right,
                _ => left / right,
            })
        }
    }
    //: end
}
