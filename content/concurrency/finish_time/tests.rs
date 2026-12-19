#[track_caller]
fn check(tasks: &[u32], workers: usize, expected: u32) {
    let what = format!("finish_time(&{tasks:?}, {workers})");
    check_equal(&what, finish_time(tasks, workers), expected);
}

fn test_one_worker() {
    check(&[3, 2, 4, 1, 2], 1, 12);
}

fn test_two_workers() {
    check(&[3, 2, 4, 1, 2], 2, 6);
}

fn test_more_workers_than_tasks() {
    check(&[3, 2, 4], 10, 4);
}

fn test_a_long_task() {
    check(&[1, 1, 1, 1, 8], 4, 9);
    check(&[8, 1, 1, 1, 1], 4, 8);
}

fn main() {
    run_tests![
        test_one_worker,
        test_two_workers,
        test_more_workers_than_tasks,
        test_a_long_task,
    ];
}
