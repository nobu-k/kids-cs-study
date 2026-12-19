#[track_caller]
fn check(instruction: Instruction, value: i64, call: Option<Call>, position: usize, after: i64) {
    let mut process = Process::new(&[Add(0), instruction, Add(0)]);
    process.position = 1;
    process.value = value;
    let what = format!("step with {instruction:?}: the result, the position and the value");
    let result = step(&mut process);
    check_equal(
        &what,
        (result, process.position, process.value),
        (call, position, after),
    );
}

fn test_add() {
    check(Add(5), 2, None, 2, 7);
}

fn test_jump() {
    check(Jump(0), 3, None, 0, 3);
}

fn test_jump_with_zero() {
    check(Jump(0), 0, None, 2, 0);
}

fn test_system_call() {
    check(
        Instruction::Call(Call::Sleep(3)),
        4,
        Some(Call::Sleep(3)),
        2,
        4,
    );
}

fn main() {
    run_tests![test_add, test_jump, test_jump_with_zero, test_system_call,];
}
