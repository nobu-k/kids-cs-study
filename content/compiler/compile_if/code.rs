/// Returns the code for an If.
fn compile_if(condition: &Expression, then: &Block, otherwise: &Block) -> Code {
    let mut code = compile_expression(condition);
    let then = compile_block(then);
    let otherwise = compile_block(otherwise);
    //: begin
    code.push(Instruction::SkipIfZero(then.len() as isize + 1));
    code.extend(then);
    code.push(Instruction::Skip(otherwise.len() as isize));
    code.extend(otherwise);
    code
    //: end
}
