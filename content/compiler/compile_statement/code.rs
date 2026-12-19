/// Returns the code for all statements of a block.
fn compile_block(block: &Block) -> Code {
    block.iter().flat_map(compile_statement).collect()
}

/// Returns the code for a statement. It leaves nothing on the stack.
fn compile_statement(statement: &Statement) -> Code {
    match statement {
        //: bug
        Statement::Set(name, value) => todo!("calculate the value and store it"),
        Statement::Print(value) => todo!("calculate the value and print it"),
        //: begin
        Statement::Set(name, value) => {
            let mut code = compile_expression(value);
            code.push(Instruction::Store(name));
            code
        }
        Statement::Print(value) => {
            let mut code = compile_expression(value);
            code.push(Instruction::Print);
            code
        }
        //: end
        Statement::If(condition, then, otherwise) => compile_if(condition, then, otherwise),
        Statement::While(condition, body) => compile_while(condition, body),
        Statement::Function(..) => panic!("functions are not supported"),
    }
}
