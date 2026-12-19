#[track_caller]
fn check(base: u64, exponent: u32, expected: u64) {
    check_equal(
        &format!("power({base}, {exponent})"),
        power(base, exponent),
        expected,
    );
}

fn test_even_exponent() {
    check(3, 4, 81);
}

fn test_odd_exponent() {
    check(3, 5, 243);
}

fn test_exponent_one() {
    check(7, 1, 7);
}

fn test_exponent_zero() {
    check(7, 0, 1);
}

fn test_base_zero() {
    check(0, 3, 0);
}

fn test_larger_numbers() {
    check(2, 30, 1_073_741_824);
    check(3, 20, 3_486_784_401);
}

fn test_exponent_of_a_million() {
    check(1, 1_000_000, 1);
}

fn main() {
    run_tests![
        test_even_exponent,
        test_odd_exponent,
        test_exponent_one,
        test_exponent_zero,
        test_base_zero,
        test_larger_numbers,
        test_exponent_of_a_million,
    ];
}
