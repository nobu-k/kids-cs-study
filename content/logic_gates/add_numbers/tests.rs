#[track_caller]
fn check(a: u32, b: u32, count: usize, expected: u32) {
    let result = add_numbers(&to_bits(a, count), &to_bits(b, count));
    let what = format!("the bits of {a} + {b}");
    check_equal(&what, result, to_bits(expected, count));
}

fn test_without_a_carry() {
    check(5, 2, 4, 7);
}

fn test_with_carries() {
    check(3, 1, 4, 4);
    check(5, 7, 4, 12);
    check(85, 91, 8, 176);
}

fn test_the_result_does_not_fit() {
    check(15, 1, 4, 0);
    check(200, 100, 8, 44);
}

fn main() {
    run_tests![
        test_without_a_carry,
        test_with_carries,
        test_the_result_does_not_fit,
    ];
}
