/// Returns the code that leaves the value of the expression on the stack.
fn compile_expression(expression: &Expression) -> Code {
    match expression {
        //: bug
        Expression::Number(value) => todo!("one instruction"),
        Expression::Name(name) => todo!("one instruction"),
        Expression::Operation(left, operator, right) => todo!("both sides, and one more"),
        //: begin
        Expression::Number(value) => vec![Instruction::Push(*value)],
        Expression::Name(name) => vec![Instruction::Load(name)],
        Expression::Operation(left, operator, right) => {
            let mut code = compile_expression(left);
            code.extend(compile_expression(right));
            code.push(Instruction::Calculate(operator));
            code
        }
        //: end
        Expression::Call(..) => panic!("functions are not supported"),
    }
}
