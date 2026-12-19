#[track_caller]
fn check(times: &[u64], quiet: u64, expected: Vec<u64>) {
    let what = format!("key_presses(&{times:?}, {quiet:?})");
    check_equal(&what, key_presses(times, quiet), expected);
}

fn test_two_presses() {
    check(&[100, 102, 103, 107, 250, 251], 20, vec![100, 250]);
}

fn test_exactly_long_enough() {
    check(&[0, 20, 40], 20, vec![0, 20, 40]);
}

fn test_a_long_row_of_signals() {
    check(&[0, 8, 16, 24, 32], 20, vec![0, 24]);
}

fn test_no_signals() {
    check(&[], 20, vec![]);
}

fn main() {
    run_tests![
        test_two_presses,
        test_exactly_long_enough,
        test_a_long_row_of_signals,
        test_no_signals,
    ];
}
