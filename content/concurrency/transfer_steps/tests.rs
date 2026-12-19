fn test_both_locks_are_used() {
    for (source, target) in [(0, 1), (1, 0)] {
        let mut steps = transfer_steps(source, target);
        steps.sort();
        let expected = vec![("lock", 0), ("lock", 1), ("unlock", 0), ("unlock", 1)];
        let what = format!("the sorted steps of transfer_steps({source}, {target})");
        check_equal(&what, steps, expected);
    }
}

fn test_the_smaller_one_first() {
    let steps = transfer_steps(1, 0);
    let expected = vec![("lock", 0), ("lock", 1)];
    check_equal("transfer_steps(1, 0)[..2]", steps[..2].to_vec(), expected);
}

fn test_no_deadlock_in_any_order() {
    let programs = [transfer_steps(0, 1), transfer_steps(1, 0)];
    for order in all_orders(4, 4) {
        let what = format!("has_deadlock(&programs, &{order:?})");
        check_equal(&what, has_deadlock(&programs, &order), false);
    }
}

fn main() {
    run_tests![
        test_both_locks_are_used,
        test_the_smaller_one_first,
        test_no_deadlock_in_any_order,
    ];
}
