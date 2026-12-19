#[track_caller]
fn check(tasks: &[(u32, u32)], expected: usize) {
    let what = format!("next_task(&{tasks:?})");
    check_equal(&what, next_task(tasks), expected);
}

fn test_the_example() {
    check(&[(5, 0), (4, 12), (1, 60)], 2);
}

fn test_nobody_has_waited() {
    check(&[(1, 0), (9, 0), (3, 0)], 1);
}

fn test_several_are_equal() {
    check(&[(2, 10), (3, 0), (3, 5)], 0);
}

fn test_almost_old_enough() {
    check(&[(5, 0), (1, 49)], 0);
}

fn main() {
    run_tests![
        test_the_example,
        test_nobody_has_waited,
        test_several_are_equal,
        test_almost_old_enough,
    ];
}
