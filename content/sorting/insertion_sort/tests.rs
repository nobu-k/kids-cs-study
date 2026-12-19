#[track_caller]
fn check(numbers: &[u64]) {
    let mut result = numbers.to_vec();
    insertion_sort(&mut result);
    let mut expected = numbers.to_vec();
    expected.sort();
    check_equal(&format!("insertion_sort of {numbers:?}"), result, expected);
}

fn test_a_few_numbers() {
    check(&[2, 7, 9, 5]);
    check(&[3, 1, 2]);
}

fn test_the_smallest_number_is_last() {
    check(&[4, 5, 6, 1]);
}

fn test_sorted_and_reversed_numbers() {
    check(&[1, 2, 3, 4, 5]);
    check(&[5, 4, 3, 2, 1]);
}

fn test_equal_numbers() {
    check(&[2, 1, 2, 1, 2]);
}

fn test_short_lists() {
    check(&[]);
    check(&[8]);
}

fn test_many_numbers() {
    let mut numbers = many_numbers(200, 1000);
    let mut expected = numbers.clone();
    expected.sort();
    insertion_sort(&mut numbers);
    let is_right = numbers == expected;
    check_equal("insertion_sort with 200 numbers is right", is_right, true);
}

fn main() {
    run_tests![
        test_a_few_numbers,
        test_the_smallest_number_is_last,
        test_sorted_and_reversed_numbers,
        test_equal_numbers,
        test_short_lists,
        test_many_numbers,
    ];
}
