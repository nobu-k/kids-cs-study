#[track_caller]
fn check(tasks: &[(u32, u32)], expected: usize) {
    let what = format!("missed(&{tasks:?})");
    check_equal(&what, missed(tasks), expected);
}

fn test_everything_in_time() {
    check(&[(4, 10), (2, 3), (3, 6)], 0);
}

fn test_exactly_in_time() {
    check(&[(5, 5), (5, 10)], 0);
}

fn test_too_much_work() {
    check(&[(5, 4), (1, 5), (1, 20)], 2);
}

fn test_nothing_to_do() {
    check(&[], 0);
}

fn main() {
    run_tests![
        test_everything_in_time,
        test_exactly_in_time,
        test_too_much_work,
        test_nothing_to_do,
    ];
}
