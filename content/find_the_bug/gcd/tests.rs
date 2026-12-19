#[track_caller]
fn check(a: u64, b: u64, expected: u64) {
    check_equal(&format!("gcd({a}, {b})"), gcd(a, b), expected);
}

fn test_one_number_divides_the_other() {
    check(12, 4, 4);
}

fn test_a_common_divisor() {
    check(18, 12, 6);
    check(12, 18, 6);
}

fn test_no_common_divisor() {
    check(9, 8, 1);
}

fn test_zero() {
    check(7, 0, 7);
    check(0, 7, 7);
}

fn test_large_numbers() {
    check(1071, 462, 21);
}

fn main() {
    run_tests![
        test_one_number_divides_the_other,
        test_a_common_divisor,
        test_no_common_divisor,
        test_zero,
        test_large_numbers,
    ];
}
