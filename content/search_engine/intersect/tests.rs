#[track_caller]
fn check(first: &[usize], second: &[usize], expected: Vec<usize>) {
    let what = format!("intersect(&{first:?}, &{second:?})");
    check_equal(&what, intersect(first, second), expected);
}

fn test_white_whale() {
    check(&[0, 3, 5, 8, 9], &[0, 2, 5, 7, 9], vec![0, 5, 9]);
}

fn test_nothing_in_common() {
    check(&[1, 3, 5], &[2, 4, 6], vec![]);
}

fn test_one_list_is_contained_in_the_other_one() {
    check(&[2, 4], &[1, 2, 3, 4, 5], vec![2, 4]);
}

fn test_an_empty_list() {
    check(&[], &[1, 2], vec![]);
    check(&[1, 2], &[], vec![]);
}

fn main() {
    run_tests![
        test_white_whale,
        test_nothing_in_common,
        test_one_list_is_contained_in_the_other_one,
        test_an_empty_list,
    ];
}
