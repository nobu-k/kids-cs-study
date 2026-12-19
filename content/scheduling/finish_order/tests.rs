#[track_caller]
fn check(times: &[i64], expected: Vec<usize>) {
    let what = format!("finish_order(&{times:?})");
    check_equal(&what, finish_order(times), expected);
}

fn test_short_tasks_first() {
    check(&[10, 1, 1], vec![1, 2, 0]);
}

fn test_three_kinds_of_tasks() {
    check(&[20, 3, 1, 5], vec![2, 1, 3, 0]);
}

fn test_all_are_equal() {
    check(&[2, 2, 2], vec![0, 1, 2]);
}

fn test_turns_on_the_lowest_level() {
    check(&[15, 8, 12], vec![1, 0, 2]);
}

fn test_no_tasks() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_short_tasks_first,
        test_three_kinds_of_tasks,
        test_all_are_equal,
        test_turns_on_the_lowest_level,
        test_no_tasks,
    ];
}
