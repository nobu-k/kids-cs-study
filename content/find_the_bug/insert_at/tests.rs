#[track_caller]
fn check(numbers: &[i64], position: usize, value: i64, expected: &[i64]) {
    let mut result = numbers.to_vec();
    insert_at(&mut result, position, value);
    let what = format!("{numbers:?} after insert_at(&mut numbers, {position}, {value})");
    check_equal(&what, result.as_slice(), expected);
}

fn test_at_the_end() {
    check(&[5, 6, 7], 3, 9, &[5, 6, 7, 9]);
}

fn test_before_the_last_one() {
    check(&[5, 6, 7], 2, 9, &[5, 6, 9, 7]);
}

fn test_in_the_middle() {
    check(&[5, 6, 7], 1, 9, &[5, 9, 6, 7]);
}

fn test_at_the_beginning() {
    check(&[5, 6, 7, 8], 0, 9, &[9, 5, 6, 7, 8]);
}

fn test_an_empty_vector() {
    check(&[], 0, 9, &[9]);
}

fn main() {
    run_tests![
        test_at_the_end,
        test_before_the_last_one,
        test_in_the_middle,
        test_at_the_beginning,
        test_an_empty_vector,
    ];
}
