#[track_caller]
fn check(phases: &[Vec<u32>], expected: u32) {
    let what = format!("total_time(&{phases:?})");
    check_equal(&what, total_time(phases), expected);
}

fn test_the_example() {
    check(&[vec![4, 2, 8], vec![6, 3, 2]], 14);
}

fn test_equal_work() {
    check(&[vec![5, 5], vec![5, 5]], 10);
}

fn test_one_slow_thread() {
    check(&[vec![1, 1, 1, 100]], 100);
}

fn test_nothing_to_do() {
    check(&[], 0);
}

fn main() {
    run_tests![
        test_the_example,
        test_equal_work,
        test_one_slow_thread,
        test_nothing_to_do,
    ];
}
