const PRINT: Instruction = Instruction::Call(Call::Print);
const EXIT: Instruction = Instruction::Call(Call::Exit);

fn countdown(start: i64) -> Vec<Instruction> {
    vec![Add(start), PRINT, Add(-1), Jump(1), EXIT]
}

fn sleep(time: u64) -> Instruction {
    Instruction::Call(Call::Sleep(time))
}

#[track_caller]
fn check(programs: &[Vec<Instruction>], expected: &[i64]) {
    let mut processes: Vec<Process> = programs
        .iter()
        .map(|program| Process::new(program))
        .collect();
    let what = format!("run_kernel with {} programs", programs.len());
    let output = run_kernel(&mut processes);
    println!("The programs have printed: {output:?}");
    check_equal(&what, output, expected.to_vec());
}

fn test_one_program() {
    check(&[countdown(3)], &[3, 2, 1]);
}

fn test_two_programs_take_turns() {
    let expected = [3, 13, 2, 12, 1, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
    check(&[countdown(3), countdown(13)], &expected);
}

fn test_a_sleeping_program() {
    check(
        &[vec![Add(99), sleep(5), PRINT, EXIT], countdown(3)],
        &[3, 2, 1, 99],
    );
}

fn test_an_endless_loop_does_not_stop_the_others() {
    check(&[vec![Add(1), Jump(0)], countdown(3)], &[3, 2, 1]);
}

fn test_nobody_is_ready() {
    check(&[vec![sleep(20), Add(5), PRINT, EXIT]], &[5]);
}

fn main() {
    run_tests![
        test_one_program,
        test_two_programs_take_turns,
        test_a_sleeping_program,
        test_an_endless_loop_does_not_stop_the_others,
        test_nobody_is_ready,
    ];
}
