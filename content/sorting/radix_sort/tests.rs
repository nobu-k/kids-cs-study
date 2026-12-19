#[track_caller]
fn check_digit(numbers: &[u64], power: u64, expected: &[u64]) {
    let what = format!("sort_by_digit(&{numbers:?}, {power})");
    check_equal(&what, sort_by_digit(numbers, power), expected.to_vec());
}

fn test_the_ones() {
    check_digit(&[45, 170, 24, 2], 1, &[170, 2, 24, 45]);
}

fn test_the_tens() {
    check_digit(&[170, 2, 24, 45], 10, &[2, 24, 45, 170]);
}

fn test_a_digit_that_is_missing_counts_as_zero() {
    check_digit(&[150, 7, 30], 100, &[7, 30, 150]);
}

fn test_the_same_digit() {
    check_digit(&[29, 21, 25, 10], 10, &[10, 29, 21, 25]);
}

fn test_radix_sort() {
    let numbers = [170, 45, 75, 90, 802, 24, 2, 66];
    let mut expected = numbers.to_vec();
    expected.sort();
    check_equal(
        &format!("radix_sort(&{numbers:?})"),
        radix_sort(&numbers),
        expected,
    );
}

fn test_radix_sort_with_many_numbers() {
    let numbers = many_numbers(500, 30000);
    let mut expected = numbers.clone();
    expected.sort();
    let is_right = radix_sort(&numbers) == expected;
    check_equal("radix_sort with 500 numbers is right", is_right, true);
}

fn main() {
    run_tests![
        test_the_ones,
        test_the_tens,
        test_a_digit_that_is_missing_counts_as_zero,
        test_the_same_digit,
        test_radix_sort,
        test_radix_sort_with_many_numbers,
    ];
}
