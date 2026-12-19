#[track_caller]
fn check(a: i64, b: i64, expected: i64) {
    let mut c = computer_with(&[a, b], 0, 0);
    let stopped = c.run(&equal_program(), 1000);
    check_equal(&format!("the program stops for {a} and {b}"), stopped, true);
    check_equal(
        &format!("the output for {a} and {b}"),
        c.output,
        vec![expected],
    );
}

fn test_equal_numbers() {
    check(5, 5, 1);
    check(0, 0, 1);
}

fn test_different_numbers() {
    check(5, 6, 0);
    check(7, 0, 0);
    check(-5, 5, 0);
}

fn main() {
    run_tests![test_equal_numbers, test_different_numbers];
}
