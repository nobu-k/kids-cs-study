#[track_caller]
fn check(turns: &[u32], expected: (u32, u32)) {
    let what = format!("run_swaps(&{turns:?})");
    check_equal(&what, run_swaps(turns), expected);
}

fn test_one_after_the_other() {
    check(&[0, 0, 1, 1], (2, 0));
}

fn test_somebody_was_faster() {
    check(&[0, 1, 1, 0], (1, 1));
}

fn test_and_try_again() {
    check(&[0, 1, 1, 0, 0, 0], (2, 1));
}

fn test_three_at_the_same_time() {
    check(&[0, 1, 2, 0, 1, 2], (1, 2));
}

fn test_nobody() {
    check(&[], (0, 0));
}

fn main() {
    run_tests![
        test_one_after_the_other,
        test_somebody_was_faster,
        test_and_try_again,
        test_three_at_the_same_time,
        test_nobody,
    ];
}
