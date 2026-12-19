#[track_caller]
fn check(weights: &[u32], count: usize, expected: Vec<usize>) {
    let what = format!("fair_turns(&{weights:?}, {count:?})");
    check_equal(&what, fair_turns(weights, count), expected);
}

fn test_twice_as_much() {
    check(&[1, 2], 6, vec![0, 1, 1, 0, 1, 1]);
}

fn test_equal_weights() {
    check(&[1, 1, 1], 6, vec![0, 1, 2, 0, 1, 2]);
}

fn test_three_weights() {
    check(&[1, 2, 3], 12, vec![0, 1, 2, 2, 1, 2, 0, 1, 2, 2, 1, 2]);
}

fn test_only_one_task() {
    check(&[4], 3, vec![0, 0, 0]);
}

fn main() {
    run_tests![
        test_twice_as_much,
        test_equal_weights,
        test_three_weights,
        test_only_one_task,
    ];
}
