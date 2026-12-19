#[track_caller]
fn check(numbers: &[i64], target: i64, expected: Option<(usize, usize)>) {
    check_equal(
        &format!("pair_in_sorted(&{numbers:?}, {target})"),
        pair_in_sorted(numbers, target),
        expected,
    );
}

fn test_at_both_ends() {
    check(&[2, 3, 7, 11, 15, 19], 21, Some((0, 5)));
}

fn test_one_step_inside() {
    check(&[2, 3, 7, 11, 15, 19], 22, Some((1, 5)));
}

fn test_in_the_middle() {
    check(&[1, 5, 6, 20], 11, Some((1, 2)));
}

fn test_negative_numbers() {
    check(&[-8, -3, 1, 4, 10], -2, Some((1, 2)));
}

fn test_equal_numbers() {
    check(&[1, 4, 4, 9], 8, Some((1, 2)));
}

fn test_no_pair() {
    check(&[1, 2, 4], 7, None);
}

fn test_a_number_cannot_be_used_twice() {
    check(&[1, 5, 12], 10, None);
}

fn test_too_few_numbers() {
    check(&[], 0, None);
    check(&[4], 4, None);
}

fn test_many_numbers() {
    let numbers: Vec<i64> = (0..200_000).map(|i| 2 * i).collect();
    check_fast("Looking for a pair in 200000 numbers", || {
        std::hint::black_box(pair_in_sorted(&numbers, 400_001));
    });
}

fn main() {
    run_tests![
        test_at_both_ends,
        test_one_step_inside,
        test_in_the_middle,
        test_negative_numbers,
        test_equal_numbers,
        test_no_pair,
        test_a_number_cannot_be_used_twice,
        test_too_few_numbers,
        test_many_numbers,
    ];
}
