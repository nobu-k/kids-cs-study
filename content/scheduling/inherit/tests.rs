#[track_caller]
fn check(priorities: &[u32], waits_for: &[Option<usize>], expected: Vec<u32>) {
    let what = format!("inherit(&{priorities:?}, &{waits_for:?})");
    check_equal(&what, inherit(priorities, waits_for), expected);
}

fn test_on_mars() {
    check(&[9, 5, 1], &[Some(2), None, None], vec![9, 5, 9]);
}

fn test_nobody_waits() {
    check(&[3, 1, 2], &[None, None, None], vec![3, 1, 2]);
}

fn test_a_chain() {
    check(
        &[1, 2, 3, 9],
        &[None, Some(0), Some(1), Some(2)],
        vec![9, 9, 9, 9],
    );
}

fn test_two_are_waiting() {
    check(&[1, 4, 6], &[None, Some(0), Some(0)], vec![6, 4, 6]);
}

fn test_the_holder_is_more_important_already() {
    check(&[8, 2], &[None, Some(0)], vec![8, 2]);
}

fn main() {
    run_tests![
        test_on_mars,
        test_nobody_waits,
        test_a_chain,
        test_two_are_waiting,
        test_the_holder_is_more_important_already,
    ];
}
