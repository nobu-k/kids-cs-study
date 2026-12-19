#[track_caller]
fn check(n: u64, expected: u64) {
    check_equal(&format!("digit_sum({n})"), digit_sum(n), expected);
}

fn test_one_digit() {
    check(7, 7);
}

fn test_two_digits() {
    check(42, 6);
}

fn test_four_digits() {
    check(4825, 19);
}

fn test_zero() {
    check(0, 0);
}

fn test_zeros_inside() {
    check(1_000_203, 6);
}

fn test_many_digits() {
    check(999_999_999_999_999_999, 162);
}

fn main() {
    run_tests![
        test_one_digit,
        test_two_digits,
        test_four_digits,
        test_zero,
        test_zeros_inside,
        test_many_digits,
    ];
}
