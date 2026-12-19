#[track_caller]
fn check(used: &[bool], files: &[Vec<usize>], expected: (Vec<usize>, Vec<usize>)) {
    let what = format!("check_disk(&{used:?}, &{files:?})");
    check_equal(&what, check_disk(used, files), expected);
}

fn test_one_of_each_kind() {
    check(
        &[true, true, true, false, true],
        &[vec![0, 1], vec![1, 4]],
        (vec![2], vec![1]),
    );
}

fn test_everything_is_fine() {
    check(&[true, true, false], &[vec![1], vec![0]], (vec![], vec![]));
}

fn test_no_files() {
    check(&[true, false, true], &[], (vec![0, 2], vec![]));
}

fn test_shared_by_three_files() {
    check(
        &[true, true],
        &[vec![0, 1], vec![0], vec![0]],
        (vec![], vec![0]),
    );
}

fn main() {
    run_tests![
        test_one_of_each_kind,
        test_everything_is_fine,
        test_no_files,
        test_shared_by_three_files,
    ];
}
