#[track_caller]
fn check(rows: &[Vec<i64>], expected: Vec<Vec<i64>>) {
    let what = format!("to_columns(&{rows:?})");
    check_equal(&what, to_columns(rows), expected);
}

fn test_three_rows() {
    check(
        &[vec![1, 1815, 474], vec![2, 1914, 248], vec![3, 1000, 120]],
        vec![vec![1, 2, 3], vec![1815, 1914, 1000], vec![474, 248, 120]],
    );
}

fn test_one_row() {
    check(&[vec![5, 6]], vec![vec![5], vec![6]]);
}

fn test_one_column() {
    check(&[vec![5], vec![6], vec![7]], vec![vec![5, 6, 7]]);
}

fn test_no_rows() {
    check(&[], vec![]);
}

fn main() {
    run_tests![test_three_rows, test_one_row, test_one_column, test_no_rows];
}
