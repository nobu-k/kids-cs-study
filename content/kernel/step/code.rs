/// Executes one instruction. Returns a system call, if there is one.
fn step(process: &mut Process) -> Option<Call> {
    let instruction = process.program[process.position];
    //: begin
    process.position += 1;
    match instruction {
        Add(number) => process.value += number,
        Jump(target) if process.value != 0 => process.position = target,
        Jump(_) => {}
        Instruction::Call(call) => return Some(call),
    }
    None
    //: end
}
