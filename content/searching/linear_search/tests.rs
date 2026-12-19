#[track_caller]
fn check(numbers: &[i64], wanted: i64, expected: Option<usize>) {
    check_equal(
        &format!("linear_search(&{numbers:?}, {wanted})"),
        linear_search(numbers, wanted),
        expected,
    );
}

fn test_find_a_number() {
    check(&[7, 2, 9, 5], 9, Some(2));
}

fn test_the_first_and_the_last_number() {
    check(&[7, 2, 9, 5], 7, Some(0));
    check(&[7, 2, 9, 5], 5, Some(3));
}

fn test_the_first_of_equal_numbers() {
    check(&[7, 2, 9, 2], 2, Some(1));
}

fn test_a_missing_number() {
    check(&[7, 2, 9, 5], 4, None);
}

fn test_an_empty_list() {
    check(&[], 1, None);
}

fn main() {
    run_tests![
        test_find_a_number,
        test_the_first_and_the_last_number,
        test_the_first_of_equal_numbers,
        test_a_missing_number,
        test_an_empty_list,
    ];
}
