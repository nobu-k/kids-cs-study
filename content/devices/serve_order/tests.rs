#[track_caller]
fn check(requests: &[u32], head: u32, expected: Vec<u32>) {
    let what = format!("serve_order(&{requests:?}, {head:?})");
    check_equal(&what, serve_order(requests, head), expected);
}

fn test_the_example() {
    check(&[95, 10, 60, 20], 50, vec![60, 95, 20, 10]);
}

fn test_nothing_above() {
    check(&[10, 30, 20], 50, vec![30, 20, 10]);
}

fn test_exactly_at_the_head() {
    check(&[70, 50, 20], 50, vec![50, 70, 20]);
}

fn test_the_same_track_twice() {
    check(&[60, 10, 60], 50, vec![60, 60, 10]);
}

fn test_no_requests() {
    check(&[], 50, vec![]);
}

fn main() {
    run_tests![
        test_the_example,
        test_nothing_above,
        test_exactly_at_the_head,
        test_the_same_track_twice,
        test_no_requests,
    ];
}
