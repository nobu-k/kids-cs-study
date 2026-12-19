#[track_caller]
fn check(text: &str, expected: &str) {
    let result = run_machine(&increment_rules(), text);
    check_equal(
        &format!("the tape that began with {text}"),
        result.as_str(),
        expected,
    );
}

fn test_the_last_digit_is_zero() {
    check("100", "101");
}

fn test_a_carry() {
    check("1011", "1100");
}

fn test_one_more_digit() {
    check("111", "1000");
}

fn test_many_numbers() {
    for number in 0..64 {
        check(&format!("{number:b}"), &format!("{:b}", number + 1));
    }
}

fn main() {
    run_tests![
        test_the_last_digit_is_zero,
        test_a_carry,
        test_one_more_digit,
        test_many_numbers,
    ];
}
