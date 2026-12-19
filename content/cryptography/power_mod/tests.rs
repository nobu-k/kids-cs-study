#[track_caller]
fn check(base: u64, exponent: u64, modulus: u64, expected: u64) {
    let what = format!("power_mod({base}, {exponent}, {modulus})");
    check_equal(&what, power_mod(base, exponent, modulus), expected);
}

fn test_small_numbers() {
    check(3, 13, 7, 3);
    check(2, 10, 1000, 24);
}

fn test_exponent_zero() {
    check(5, 0, 7, 1);
}

fn test_a_large_exponent() {
    check(5, 1000, 23, 9);
    check(3, 1_000_000_006, 1_000_000_007, 1);
    check(2, 1_000_000_000_000, 1_000_003, 16);
}

fn main() {
    run_tests![
        test_small_numbers,
        test_exponent_zero,
        test_a_large_exponent
    ];
}
