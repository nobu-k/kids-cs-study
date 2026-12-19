#[track_caller]
fn check(numbers: &[i64], expected: i64) {
    check_equal(
        &format!("largest(&{numbers:?})"),
        largest(numbers),
        expected,
    );
}

fn test_positive_numbers() {
    check(&[3, 8, 5], 8);
}

fn test_the_last_one_is_the_largest() {
    check(&[1, 2, 3], 3);
}

fn test_some_negative_numbers() {
    check(&[-4, 7, -2], 7);
}

fn test_only_negative_numbers() {
    check(&[-4, -1, -9], -1);
}

fn test_a_single_number() {
    check(&[-5], -5);
}

fn main() {
    run_tests![
        test_positive_numbers,
        test_the_last_one_is_the_largest,
        test_some_negative_numbers,
        test_only_negative_numbers,
        test_a_single_number,
    ];
}
