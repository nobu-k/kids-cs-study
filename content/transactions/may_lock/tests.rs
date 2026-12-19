#[track_caller]
fn check(locks: &[(u32, &str)], transaction: u32, kind: &str, expected: bool) {
    let what = format!("may_lock(&{locks:?}, {transaction:?}, {kind:?})");
    check_equal(&what, may_lock(locks, transaction, kind), expected);
}

fn test_nobody_has_a_lock() {
    check(&[], 1, "read", true);
    check(&[], 1, "write", true);
}

fn test_others_are_reading() {
    check(&[(2, "read"), (3, "read")], 1, "read", true);
    check(&[(2, "read"), (3, "read")], 1, "write", false);
}

fn test_somebody_is_writing() {
    check(&[(2, "write")], 1, "read", false);
    check(&[(2, "write")], 1, "write", false);
}

fn test_the_own_lock_does_not_matter() {
    check(&[(1, "read")], 1, "write", true);
    check(&[(1, "write")], 1, "read", true);
}

fn main() {
    run_tests![
        test_nobody_has_a_lock,
        test_others_are_reading,
        test_somebody_is_writing,
        test_the_own_lock_does_not_matter,
    ];
}
