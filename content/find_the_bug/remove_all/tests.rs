#[track_caller]
fn check(numbers: &[i64], value: i64, expected: &[i64]) {
    let mut result = numbers.to_vec();
    remove_all(&mut result, value);
    let what = format!("{numbers:?} after remove_all(&mut numbers, {value})");
    check_equal(&what, result.as_slice(), expected);
}

fn test_one_element() {
    check(&[1, 2, 3], 2, &[1, 3]);
}

fn test_elements_at_both_ends() {
    check(&[2, 1, 3, 2], 2, &[1, 3]);
}

fn test_elements_next_to_each_other() {
    check(&[1, 2, 2, 3], 2, &[1, 3]);
}

fn test_all_elements() {
    check(&[2, 2, 2], 2, &[]);
}

fn test_nothing_to_remove() {
    check(&[1, 3], 2, &[1, 3]);
}

fn main() {
    run_tests![
        test_one_element,
        test_elements_at_both_ends,
        test_elements_next_to_each_other,
        test_all_elements,
        test_nothing_to_remove,
    ];
}
