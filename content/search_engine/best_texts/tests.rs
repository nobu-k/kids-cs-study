#[track_caller]
fn check(scores: &[u32], count: usize, expected: Vec<usize>) {
    let what = format!("best_texts(&{scores:?}, {count:?})");
    check_equal(&what, best_texts(scores, count), expected);
}

fn test_the_best_three() {
    check(&[7, 0, 9, 2, 9], 3, vec![2, 4, 0]);
}

fn test_fewer_than_wanted() {
    check(&[0, 3, 0], 10, vec![1]);
}

fn test_all_are_equal() {
    check(&[4, 4, 4, 4], 2, vec![0, 1]);
}

fn test_nothing_fits() {
    check(&[0, 0], 5, vec![]);
}

fn main() {
    run_tests![
        test_the_best_three,
        test_fewer_than_wanted,
        test_all_are_equal,
        test_nothing_fits,
    ];
}
