/// Returns statements that execute the body `count` times.
fn repeat(count: Expression, mut body: Block) -> Block {
    //: begin
    let compare = |operator, number| {
        let (left, right) = (Expression::Name("left"), Expression::Number(number));
        Expression::Operation(Box::new(left), operator, Box::new(right))
    };
    body.push(Statement::Set("left", compare("-", 1)));
    vec![
        Statement::Set("left", count),
        Statement::While(compare(">", 0), body),
    ]
    //: end
}
