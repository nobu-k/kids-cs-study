#[track_caller]
fn check(numbers: &[i32], expected: &[Option<i32>]) {
    let what = format!("next_greater(&{numbers:?})");
    check_equal(&what, next_greater(numbers), expected.to_vec());
}

fn test_temperatures() {
    check(
        &[20, 18, 15, 19, 23, 21],
        &[Some(23), Some(19), Some(19), Some(23), None, None],
    );
}

fn test_rising_numbers() {
    check(&[1, 2, 3], &[Some(2), Some(3), None]);
}

fn test_falling_numbers() {
    check(&[3, 2, 1], &[None, None, None]);
}

fn test_equal_numbers_are_not_greater() {
    check(&[2, 2, 3], &[Some(3), Some(3), None]);
}

fn test_no_numbers() {
    check(&[], &[]);
}

fn test_many_numbers_in_a_single_pass() {
    let numbers: Vec<i32> = (0..200_000).rev().collect();
    let start = std::time::Instant::now();
    check_equal(
        "the number of answers",
        next_greater(&numbers).len(),
        numbers.len(),
    );
    // A single pass takes a few milliseconds, searching from every position seconds.
    if start.elapsed().as_millis() > 1000 {
        panic!("this takes too long for {} numbers", numbers.len());
    }
}

fn main() {
    run_tests![
        test_temperatures,
        test_rising_numbers,
        test_falling_numbers,
        test_equal_numbers_are_not_greater,
        test_no_numbers,
        test_many_numbers_in_a_single_pass,
    ];
}
