const PRINT: Instruction = Instruction::Call(Call::Print);
const ENDLESS: [Instruction; 2] = [Add(1), Jump(0)];
const TALKATIVE: [Instruction; 4] = [Add(1), Add(1), PRINT, Jump(0)];

#[track_caller]
fn check(program: &[Instruction], slice: usize, call: Option<Call>, value: i64) {
    let mut process = Process::new(program);
    let what = format!("run_slice with {program:?}, {slice} steps: the result and the value");
    let result = run_slice(&mut process, slice);
    check_equal(&what, (result, process.value), (call, value));
}

fn test_the_time_is_over() {
    check(&ENDLESS, 3, None, 2);
    check(&ENDLESS, 1000, None, 500);
}

fn test_a_system_call() {
    check(&TALKATIVE, 100, Some(Call::Print), 2);
}

fn test_just_not_reached() {
    check(&TALKATIVE, 2, None, 2);
    check(&TALKATIVE, 3, Some(Call::Print), 2);
}

fn main() {
    run_tests![
        test_the_time_is_over,
        test_a_system_call,
        test_just_not_reached,
    ];
}
