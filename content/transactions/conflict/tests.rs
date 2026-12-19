#[track_caller]
fn check(first: (u32, &str, &str), second: (u32, &str, &str), expected: bool) {
    let what = format!("conflict({first:?}, {second:?})");
    check_equal(&what, conflict(first, second), expected);
}

fn test_two_reads() {
    check((1, "read", "seat 12"), (2, "read", "seat 12"), false);
}

fn test_read_and_write() {
    check((1, "read", "seat 12"), (2, "write", "seat 12"), true);
    check((1, "write", "seat 12"), (2, "read", "seat 12"), true);
}

fn test_two_writes() {
    check((1, "write", "seat 12"), (2, "write", "seat 12"), true);
}

fn test_different_items() {
    check((1, "write", "seat 12"), (2, "write", "seat 13"), false);
}

fn test_the_same_transaction() {
    check((1, "read", "seat 12"), (1, "write", "seat 12"), false);
}

fn main() {
    run_tests![
        test_two_reads,
        test_read_and_write,
        test_two_writes,
        test_different_items,
        test_the_same_transaction,
    ];
}
