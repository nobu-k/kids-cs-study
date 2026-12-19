#[track_caller]
fn check(numbers: &[u64]) {
    let mut expected = numbers.to_vec();
    expected.sort();
    check_equal(
        &format!("merge_sort(&{numbers:?})"),
        merge_sort(numbers),
        expected,
    );
}

fn test_four_numbers() {
    check(&[7, 2, 9, 5]);
}

fn test_an_odd_number_of_numbers() {
    check(&[3, 1, 2]);
    check(&[5, 1, 4, 2, 3]);
}

fn test_short_lists() {
    check(&[]);
    check(&[8]);
    check(&[2, 1]);
}

fn test_equal_numbers() {
    check(&[2, 1, 2, 1, 2, 2]);
}

fn test_many_numbers() {
    let numbers = many_numbers(5000, 10000);
    let mut expected = numbers.clone();
    expected.sort();
    let is_right = merge_sort(&numbers) == expected;
    check_equal("merge_sort with 5000 numbers is right", is_right, true);
}

fn main() {
    run_tests![
        test_four_numbers,
        test_an_odd_number_of_numbers,
        test_short_lists,
        test_equal_numbers,
        test_many_numbers,
    ];
}
