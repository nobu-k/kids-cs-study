const FIRST: [Step; 4] = [("lock", 0), ("lock", 1), ("unlock", 1), ("unlock", 0)];
const SECOND: [Step; 4] = [("lock", 1), ("lock", 0), ("unlock", 0), ("unlock", 1)];

#[track_caller]
fn check(first: &[Step], second: &[Step], order: &[usize], expected: bool) {
    let what = format!("has_deadlock(&[vec!{first:?}, vec!{second:?}], &{order:?})");
    let result = has_deadlock(&[first.to_vec(), second.to_vec()], order);
    check_equal(&what, result, expected);
}

fn test_taking_turns() {
    check(&FIRST, &SECOND, &[0, 1], true);
}

fn test_a_lucky_order() {
    check(&FIRST, &SECOND, &[0, 0, 0, 0, 1], false);
}

fn test_the_same_order_of_locks() {
    check(&FIRST, &FIRST, &[0, 1], false);
    check(&FIRST, &FIRST, &[1, 0, 1], false);
}

fn test_a_single_thread() {
    check(&FIRST, &[], &[0, 1], false);
}

fn main() {
    run_tests![
        test_taking_turns,
        test_a_lucky_order,
        test_the_same_order_of_locks,
        test_a_single_thread,
    ];
}
