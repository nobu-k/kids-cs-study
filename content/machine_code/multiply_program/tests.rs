#[track_caller]
fn check(a: i64, b: i64) {
    let mut c = computer_with(&[a, b, 0, 1], 0, 0);
    let stopped = c.run(&multiply_program(), 1000);
    check_equal(&format!("the program stops for {a} and {b}"), stopped, true);
    check_equal(&format!("the result of {a} times {b}"), c.memory[2], a * b);
}

fn test_small_numbers() {
    check(3, 4);
    check(1, 1);
    check(7, 2);
}

fn test_zero() {
    check(0, 5);
    check(5, 0);
    check(0, 0);
}

fn test_larger_numbers() {
    check(12, 12);
    check(25, 41);
}

fn main() {
    run_tests![test_small_numbers, test_zero, test_larger_numbers];
}
