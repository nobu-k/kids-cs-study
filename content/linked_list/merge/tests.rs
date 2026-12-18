#[track_caller]
fn check_merge(values: &[i32], others: &[i32], expected: &[i32]) {
    let mut l = list_of(values);
    l.merge(list_of(others));
    let what = format!("the elements of {values:?} merged with {others:?}");
    check_equal(&what, elements(&l), expected.to_vec());
}

fn test_merge_two_lists() {
    check_merge(&[2, 7, 9], &[1, 5], &[1, 2, 5, 7, 9]);
}

fn test_merge_when_one_list_is_smaller() {
    check_merge(&[1, 2], &[5, 7, 9], &[1, 2, 5, 7, 9]);
    check_merge(&[5, 7, 9], &[1, 2], &[1, 2, 5, 7, 9]);
}

fn test_merge_equal_elements() {
    check_merge(&[1, 2, 2], &[2, 3], &[1, 2, 2, 2, 3]);
}

fn test_merge_empty_lists() {
    check_merge(&[1, 2], &[], &[1, 2]);
    check_merge(&[], &[1, 2], &[1, 2]);
    check_merge(&[], &[], &[]);
}

fn main() {
    run_tests![
        test_merge_two_lists,
        test_merge_when_one_list_is_smaller,
        test_merge_equal_elements,
        test_merge_empty_lists,
    ];
}
