#[track_caller]
fn check(low: usize, high: usize, expected: i64) {
    let numbers = [3, 1, 4, 1, 5];
    let prefix = prefix_sums(&numbers);
    check_equal(
        &format!("the sum of {numbers:?} from {low} up to {high}"),
        range_sum(&prefix, low, high),
        expected,
    );
}

fn test_in_the_middle() {
    check(1, 4, 6);
}

fn test_from_the_beginning() {
    check(0, 3, 8);
}

fn test_up_to_the_end() {
    check(3, 5, 6);
}

fn test_all_numbers() {
    check(0, 5, 14);
}

fn test_one_number() {
    check(2, 3, 4);
}

fn test_no_numbers() {
    check(2, 2, 0);
}

fn test_negative_numbers() {
    let prefix = prefix_sums(&[5, -7, 2]);
    check_equal(
        "the sum of [5, -7, 2] from 1 up to 3",
        range_sum(&prefix, 1, 3),
        -5,
    );
}

fn main() {
    run_tests![
        test_in_the_middle,
        test_from_the_beginning,
        test_up_to_the_end,
        test_all_numbers,
        test_one_number,
        test_no_numbers,
        test_negative_numbers,
    ];
}
