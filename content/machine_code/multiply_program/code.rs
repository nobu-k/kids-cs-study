/// Returns a program that stores memory[0] * memory[1] at the address 2.
fn multiply_program() -> Vec<Instruction<'static>> {
    //: begin
    vec![
        ("load", 0),
        ("jump_if_zero", 8),
        ("subtract", 3),
        ("store", 0),
        ("load", 2),
        ("add", 1),
        ("store", 2),
        ("jump", 0),
        ("stop", 0),
    ]
    //: end
}
