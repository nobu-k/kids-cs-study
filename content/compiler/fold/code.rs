/// Returns the expression, with all operations between numbers calculated.
fn fold(expression: Expression) -> Expression {
    //: begin
    let Expression::Operation(left, operator, right) = expression else {
        return expression;
    };
    match (fold(*left), fold(*right)) {
        (Expression::Number(left), Expression::Number(right)) => {
            Expression::Number(apply(operator, left, right))
        }
        (left, right) => Expression::Operation(Box::new(left), operator, Box::new(right)),
    }
    //: end
}
