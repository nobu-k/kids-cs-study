#[track_caller]
fn check(a: i64, b: i64, expected: i64) {
    let mut state = state_with(&[("a", a), ("b", b)]);
    run_block(&parse(gcd_program()), &mut state);
    let what = format!("the output of your program for a = {a} and b = {b}");
    check_equal(&what, state.output, vec![expected]);
}

fn test_the_example() {
    check(48, 18, 6);
}

fn test_the_smaller_one_first() {
    check(18, 48, 6);
}

fn test_no_common_divisor() {
    check(35, 12, 1);
}

fn test_equal_numbers() {
    check(7, 7, 7);
}

fn test_large_numbers() {
    check(1071 * 1000, 462 * 1000, 21000);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_smaller_one_first,
        test_no_common_divisor,
        test_equal_numbers,
        test_large_numbers,
    ];
}
