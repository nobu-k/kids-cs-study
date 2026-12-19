#[track_caller]
fn check(numbers: &[i64], expected: i64) {
    check_equal(
        &format!("largest_sum(&{numbers:?})"),
        largest_sum(numbers),
        expected,
    );
}

fn test_in_the_middle() {
    check(&[-2, 1, -3, 4, -1, 2, 1, -5, 4], 6);
}

fn test_only_positive_numbers() {
    check(&[3, 1, 2], 6);
}

fn test_a_loss_that_is_worth_it() {
    check(&[5, -2, 4], 7);
}

fn test_a_loss_that_is_too_large() {
    check(&[5, -9, 4], 5);
}

fn test_at_the_end() {
    check(&[2, -5, 3, 4], 7);
}

fn test_only_negative_numbers() {
    check(&[-5, -2, -8], -2);
}

fn test_one_number() {
    check(&[7], 7);
}

fn test_many_numbers() {
    let numbers: Vec<i64> = (0..150_000).map(|i| i * 7919 % 2001 - 1000).collect();
    check_fast("150000 numbers", || {
        std::hint::black_box(largest_sum(&numbers));
    });
}

fn main() {
    run_tests![
        test_in_the_middle,
        test_only_positive_numbers,
        test_a_loss_that_is_worth_it,
        test_a_loss_that_is_too_large,
        test_at_the_end,
        test_only_negative_numbers,
        test_one_number,
        test_many_numbers,
    ];
}
