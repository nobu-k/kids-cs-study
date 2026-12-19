#[track_caller]
fn check(first: &[u32], second: &[u32], expected: bool) {
    let what = format!("happened_before(&{first:?}, &{second:?})");
    check_equal(&what, happened_before(first, second), expected);
}

fn test_before() {
    check(&[2, 1, 0], &[2, 3, 1], true);
    check(&[0, 0, 0], &[0, 0, 1], true);
}

fn test_after() {
    check(&[2, 3, 1], &[2, 1, 0], false);
}

fn test_neither() {
    check(&[2, 3, 1], &[3, 0, 0], false);
    check(&[3, 0, 0], &[2, 3, 1], false);
}

fn test_the_same_event() {
    check(&[1, 2, 3], &[1, 2, 3], false);
}

fn main() {
    run_tests![test_before, test_after, test_neither, test_the_same_event];
}
