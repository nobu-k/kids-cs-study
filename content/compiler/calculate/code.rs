/// Executes Push and Calculate, and returns the last value on the stack.
fn calculate(code: &[Instruction]) -> i64 {
    let mut stack: Vec<i64> = Vec::new();
    for instruction in code {
        match instruction {
            //: bug
            Instruction::Push(value) => todo!("put the value on the stack"),
            Instruction::Calculate(operator) => todo!("replace two values by the result"),
            //: begin
            Instruction::Push(value) => stack.push(*value),
            Instruction::Calculate(operator) => {
                let right = stack.pop().unwrap();
                let left = stack.pop().unwrap();
                stack.push(apply(operator, left, right));
            }
            //: end
            _ => unreachable!("only Push and Calculate are used here"),
        }
    }
    stack.pop().unwrap()
}
