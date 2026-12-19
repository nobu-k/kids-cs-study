#[track_caller]
fn check(order: &[usize]) {
    check_equal(&format!("run_locked(&{order:?})"), run_locked(order), 2);
}

fn test_taking_turns() {
    check(&[0, 1]);
}

fn test_one_after_the_other() {
    check(&[0, 0, 0, 0, 0, 1, 1, 1, 1, 1]);
}

fn test_every_order() {
    for order in all_orders(5, 5) {
        check(&order);
    }
}

fn main() {
    run_tests![
        test_taking_turns,
        test_one_after_the_other,
        test_every_order
    ];
}
