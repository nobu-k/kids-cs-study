#[track_caller]
fn check(times: &[u64], wait: u64, expected: usize) {
    let what = format!("count_interrupts(&{times:?}, {wait:?})");
    check_equal(&what, count_interrupts(times, wait), expected);
}

fn test_the_example() {
    check(&[3, 5, 9, 14, 16, 40], 10, 3);
}

fn test_exactly_at_the_end() {
    check(&[0, 10], 10, 2);
}

fn test_all_at_once() {
    check(&[5, 5, 5, 5], 1, 1);
}

fn test_without_waiting_together() {
    check(&[1, 2, 3, 4], 1, 4);
}

fn test_no_packets() {
    check(&[], 10, 0);
}

fn main() {
    run_tests![
        test_the_example,
        test_exactly_at_the_end,
        test_all_at_once,
        test_without_waiting_together,
        test_no_packets,
    ];
}
