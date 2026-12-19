#[track_caller]
fn check(n: u64, expected: u32) {
    check_equal(&format!("count_halvings({n})"), count_halvings(n), expected);
}

fn test_eight() {
    check(8, 3);
}

fn test_one() {
    check(1, 0);
}

fn test_round_down() {
    check(3, 1);
    check(7, 2);
    check(9, 3);
}

fn test_a_thousand() {
    check(1000, 9);
}

fn test_twice_as_much_is_one_more() {
    check(2000, 10);
    check(4000, 11);
}

fn test_a_billion() {
    check(1_000_000_000, 29);
}

fn main() {
    run_tests![
        test_eight,
        test_one,
        test_round_down,
        test_a_thousand,
        test_twice_as_much_is_one_more,
        test_a_billion,
    ];
}
