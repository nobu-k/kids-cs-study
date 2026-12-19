#[track_caller]
fn check(order: &[usize], expected: i32) {
    check_equal(
        &format!("run_order(&{order:?})"),
        run_order(order),
        expected,
    );
}

fn test_one_after_the_other() {
    check(&[0, 0, 0, 1, 1, 1], 2);
    check(&[1, 1, 1, 0, 0, 0], 2);
}

fn test_taking_turns() {
    check(&[0, 1, 0, 1, 0, 1], 1);
}

fn test_an_interruption() {
    // Thread 1 does everything while thread 0 is between add and write.
    check(&[0, 0, 1, 1, 1, 0], 1);
}

fn test_a_single_thread() {
    check(&[0, 0, 0], 1);
}

fn main() {
    run_tests![
        test_one_after_the_other,
        test_taking_turns,
        test_an_interruption,
        test_a_single_thread,
    ];
}
