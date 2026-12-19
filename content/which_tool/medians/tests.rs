#[track_caller]
fn check(numbers: &[i64], expected: &[i64]) {
    check_equal(
        &format!("medians({numbers:?})"),
        medians(numbers),
        expected.to_vec(),
    );
}

fn test_the_example() {
    check(&[5, 1, 9, 2, 7], &[5, 1, 5, 2, 5]);
}

fn test_one_number() {
    check(&[3], &[3]);
}

fn test_no_numbers() {
    check(&[], &[]);
}

fn test_ascending_numbers() {
    check(&[1, 2, 3, 4, 5, 6], &[1, 1, 2, 2, 3, 3]);
}

fn test_descending_numbers() {
    check(&[6, 5, 4, 3, 2, 1], &[6, 5, 5, 4, 4, 3]);
}

fn test_equal_and_negative_numbers() {
    check(&[-2, 4, 4, -2, -2], &[-2, -2, 4, -2, -2]);
}

fn test_thousands_of_numbers() {
    let numbers: Vec<i64> = scrambled(20_000).into_iter().map(i64::from).collect();
    check_fast("medians with 20,000 numbers", || {
        let last = medians(&numbers).pop();
        check_equal("the last median of 0 to 19,999", last, Some(9_999));
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_one_number,
        test_no_numbers,
        test_ascending_numbers,
        test_descending_numbers,
        test_equal_and_negative_numbers,
        test_thousands_of_numbers,
    ];
}
