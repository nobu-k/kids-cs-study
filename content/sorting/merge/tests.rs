#[track_caller]
fn check(left: &[u64], right: &[u64]) {
    let mut expected = [left, right].concat();
    expected.sort();
    check_equal(
        &format!("merge(&{left:?}, &{right:?})"),
        merge(left, right),
        expected,
    );
}

fn test_the_example() {
    check(&[2, 7, 9], &[1, 5, 8]);
}

fn test_one_list_is_much_longer() {
    check(&[4], &[1, 2, 3, 5, 6, 7]);
    check(&[1, 2, 3, 5, 6, 7], &[4]);
}

fn test_all_numbers_of_one_list_are_smaller() {
    check(&[1, 2], &[8, 9]);
    check(&[8, 9], &[1, 2]);
}

fn test_equal_numbers() {
    check(&[1, 3, 3], &[1, 3]);
}

fn test_empty_lists() {
    check(&[], &[1, 2]);
    check(&[1, 2], &[]);
    check(&[], &[]);
}

fn main() {
    run_tests![
        test_the_example,
        test_one_list_is_much_longer,
        test_all_numbers_of_one_list_are_smaller,
        test_equal_numbers,
        test_empty_lists,
    ];
}
