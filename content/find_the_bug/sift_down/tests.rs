#[track_caller]
fn check(heap: &[i64], expected: &[i64]) {
    let mut result = heap.to_vec();
    sift_down(&mut result, 0);
    let what = format!("{heap:?} after sift_down(&mut heap, 0)");
    check_equal(&what, result.as_slice(), expected);
}

fn test_it_fits_already() {
    check(&[1, 4, 2], &[1, 4, 2]);
}

fn test_only_the_left_child_is_smaller() {
    check(&[5, 3, 8], &[3, 5, 8]);
}

fn test_only_the_right_child_is_smaller() {
    check(&[5, 8, 3], &[3, 8, 5]);
}

fn test_both_children_are_smaller() {
    check(&[9, 4, 2, 7, 5], &[2, 4, 9, 7, 5]);
}

fn test_several_levels() {
    check(&[9, 2, 3, 6, 4, 8, 7], &[2, 4, 3, 6, 9, 8, 7]);
}

fn main() {
    run_tests![
        test_it_fits_already,
        test_only_the_left_child_is_smaller,
        test_only_the_right_child_is_smaller,
        test_both_children_are_smaller,
        test_several_levels,
    ];
}
