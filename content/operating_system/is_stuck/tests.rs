#[track_caller]
fn check(program: usize, expected: bool) {
    let waits_for = HashMap::from([(0, 1), (1, 2), (2, 0), (3, 4), (5, 1), (6, 3)]);
    let what = format!("is_stuck of {program} with 0 -> 1 -> 2 -> 0, 3 -> 4, 5 -> 1, 6 -> 3");
    check_equal(&what, is_stuck(&waits_for, program), expected);
}

fn test_in_the_circle() {
    check(0, true);
    check(2, true);
}

fn test_waiting_for_the_circle() {
    check(5, true);
}

fn test_somebody_will_finish() {
    check(3, false);
    check(6, false);
}

fn test_a_program_that_can_work() {
    check(4, false);
}

fn main() {
    run_tests![
        test_in_the_circle,
        test_waiting_for_the_circle,
        test_somebody_will_finish,
        test_a_program_that_can_work,
    ];
}
