/// Returns the code for a While.
fn compile_while(condition: &Expression, body: &Block) -> Code {
    let mut code = compile_expression(condition);
    let body = compile_block(body);
    //: begin
    code.push(Instruction::SkipIfZero(body.len() as isize + 1));
    code.extend(body);
    code.push(Instruction::Skip(-(code.len() as isize) - 1));
    code
    //: end
}
