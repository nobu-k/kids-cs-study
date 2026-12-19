#[track_caller]
fn check(numbers: &[i64], wanted: i64, expected: usize) {
    check_equal(
        &format!("first_at_least(&{numbers:?}, {wanted})"),
        first_at_least(numbers, wanted),
        expected,
    );
}

fn test_a_number_that_is_there() {
    check(&[2, 4, 6, 9, 12], 6, 2);
    check(&[2, 4, 6, 9, 12], 2, 0);
    check(&[2, 4, 6, 9, 12], 12, 4);
}

fn test_the_first_of_equal_numbers() {
    check(&[2, 4, 4, 4, 9, 12], 4, 1);
    check(&[5, 5, 5, 5], 5, 0);
}

fn test_a_missing_number() {
    check(&[2, 4, 4, 4, 9, 12], 5, 4);
    check(&[2, 4, 4, 4, 9, 12], 3, 1);
}

fn test_smaller_and_larger_than_all() {
    check(&[2, 4, 6], 1, 0);
    check(&[2, 4, 6], 20, 3);
}

fn test_short_lists() {
    check(&[], 1, 0);
    check(&[8], 8, 0);
    check(&[8], 9, 1);
}

fn test_a_million_numbers() {
    let numbers: Vec<i64> = (0..1_000_000).map(|i| i / 1000).collect();
    check_equal(
        "the first position of 500, if each number is there 1000 times",
        first_at_least(&numbers, 500),
        500_000,
    );
    check_fast("20000 searches in a million numbers", || {
        for i in 0..20000 {
            std::hint::black_box(first_at_least(&numbers, i % 1000));
        }
    });
}

fn main() {
    run_tests![
        test_a_number_that_is_there,
        test_the_first_of_equal_numbers,
        test_a_missing_number,
        test_smaller_and_larger_than_all,
        test_short_lists,
        test_a_million_numbers,
    ];
}
