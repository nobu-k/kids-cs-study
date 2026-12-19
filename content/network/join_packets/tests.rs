#[track_caller]
fn check(packets: &[(usize, &str)], count: usize, expected: Option<&str>) {
    let what = format!("join_packets(&{packets:?}, {count})");
    let expected = expected.map(str::to_owned);
    check_equal(&what, join_packets(packets, count), expected);
}

fn test_in_order() {
    let packets = [(0, "Hello"), (1, ", wor"), (2, "ld!")];
    check(&packets, 3, Some("Hello, world!"));
}

fn test_another_order() {
    let packets = [(2, "ld!"), (0, "Hello"), (1, ", wor")];
    check(&packets, 3, Some("Hello, world!"));
}

fn test_twice() {
    check(&[(1, "b"), (0, "a"), (1, "b"), (0, "a")], 2, Some("ab"));
}

fn test_a_packet_is_missing() {
    check(&[(2, "ld!"), (0, "Hello")], 3, None);
    check(&[(0, "Hello"), (1, ", wor")], 3, None);
    check(&[(0, "a"), (0, "a"), (0, "a")], 3, None);
}

fn main() {
    run_tests![
        test_in_order,
        test_another_order,
        test_twice,
        test_a_packet_is_missing,
    ];
}
