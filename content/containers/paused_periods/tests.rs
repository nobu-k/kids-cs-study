#[track_caller]
fn check(work: &[u32], quota: u32, expected: usize) {
    let what = format!("paused_periods(&{work:?}, {quota:?})");
    check_equal(&what, paused_periods(work, quota), expected);
}

fn test_the_example() {
    check(&[80, 10, 0, 60], 50, 2);
}

fn test_exactly_the_quota() {
    check(&[50, 50, 50], 50, 0);
}

fn test_a_long_queue() {
    check(&[200, 0, 0, 0, 0], 50, 3);
}

fn test_nothing_to_do() {
    check(&[0, 0], 50, 0);
}

fn main() {
    run_tests![
        test_the_example,
        test_exactly_the_quota,
        test_a_long_queue,
        test_nothing_to_do,
    ];
}
