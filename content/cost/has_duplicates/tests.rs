#[track_caller]
fn check(numbers: &[i64], expected: bool) {
    check_equal(
        &format!("has_duplicates({numbers:?})"),
        has_duplicates(numbers),
        expected,
    );
}

fn test_the_example() {
    check(&[7, 2, 9, 2], true);
}

fn test_neighbors() {
    check(&[4, 4, 1], true);
}

fn test_the_first_and_the_last() {
    check(&[5, 3, 8, 5], true);
}

fn test_all_different() {
    check(&[3, 1, 2], false);
}

fn test_one_number() {
    check(&[6], false);
}

fn test_no_numbers() {
    check(&[], false);
}

fn main() {
    run_tests![
        test_the_example,
        test_neighbors,
        test_the_first_and_the_last,
        test_all_different,
        test_one_number,
        test_no_numbers,
    ];
}
