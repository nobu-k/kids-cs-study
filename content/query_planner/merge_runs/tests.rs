#[track_caller]
fn check(runs: &[Vec<i64>], expected: Vec<i64>) {
    let what = format!("merge_runs(&{runs:?})");
    check_equal(&what, merge_runs(runs), expected);
}

fn test_three_runs() {
    check(
        &[vec![2, 5, 8], vec![1, 4, 9], vec![3, 7]],
        vec![1, 2, 3, 4, 5, 7, 8, 9],
    );
}

fn test_equal_numbers() {
    check(&[vec![1, 1, 2], vec![1, 2]], vec![1, 1, 1, 2, 2]);
}

fn test_an_empty_run() {
    check(&[vec![], vec![3, 4], vec![]], vec![3, 4]);
}

fn test_no_runs() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_three_runs,
        test_equal_numbers,
        test_an_empty_run,
        test_no_runs,
    ];
}
