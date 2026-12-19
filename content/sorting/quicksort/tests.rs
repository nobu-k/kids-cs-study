#[track_caller]
fn check(numbers: &[u64]) {
    let mut result = numbers.to_vec();
    quicksort(&mut result);
    let mut expected = numbers.to_vec();
    expected.sort();
    check_equal(&format!("quicksort of {numbers:?}"), result, expected);
}

fn test_the_example() {
    check(&[5, 2, 9, 5, 1, 7, 5]);
}

fn test_short_lists() {
    check(&[]);
    check(&[8]);
    check(&[2, 1]);
}

fn test_sorted_and_reversed_numbers() {
    check(&[1, 2, 3, 4, 5, 6]);
    check(&[6, 5, 4, 3, 2, 1]);
}

fn test_only_a_part() {
    let mut numbers = [9, 8, 7, 6, 5];
    sort_range(&mut numbers, 1, 4);
    check_equal(
        "sort_range of [9, 8, 7, 6, 5], 1, 4",
        numbers,
        [9, 6, 7, 8, 5],
    );
}

fn test_many_equal_numbers() {
    let mut numbers = vec![7; 3000];
    quicksort(&mut numbers);
    check_equal(
        "3000 equal numbers stay the same",
        numbers == vec![7; 3000],
        true,
    );
}

fn test_many_numbers() {
    let mut numbers = many_numbers(500, 1000);
    let mut expected = numbers.clone();
    expected.sort();
    quicksort(&mut numbers);
    let is_right = numbers == expected;
    check_equal("quicksort with 500 numbers is right", is_right, true);
}

fn main() {
    run_tests![
        test_the_example,
        test_short_lists,
        test_sorted_and_reversed_numbers,
        test_only_a_part,
        test_many_equal_numbers,
        test_many_numbers,
    ];
}
