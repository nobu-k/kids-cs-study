/// Returns a program that prints 1 if memory[0] == memory[1], and 0 otherwise.
fn equal_program() -> Vec<Instruction<'static>> {
    //: begin
    vec![
        ("load", 0),
        ("subtract", 1),
        ("jump_if_zero", 6),
        ("set", 0),
        ("print", 0),
        ("stop", 0),
        ("set", 1),
        ("print", 0),
        ("stop", 0),
    ]
    //: end
}
