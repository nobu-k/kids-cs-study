#[track_caller]
fn check(pairs: &[(u32, u32)], expected: bool) {
    let what = format!("is_serializable(&{pairs:?})");
    check_equal(&what, is_serializable(pairs), expected);
}

fn test_no_arrows() {
    check(&[], true);
}

fn test_a_chain() {
    check(&[(1, 2), (2, 3)], true);
}

fn test_a_circle_of_two() {
    check(&[(1, 2), (2, 1)], false);
}

fn test_a_circle_behind_a_chain() {
    check(&[(1, 2), (2, 3), (3, 4), (4, 2)], false);
}

fn test_two_ways_to_the_same_end() {
    check(&[(1, 2), (1, 3), (2, 4), (3, 4)], true);
}

fn main() {
    run_tests![
        test_no_arrows,
        test_a_chain,
        test_a_circle_of_two,
        test_a_circle_behind_a_chain,
        test_two_ways_to_the_same_end,
    ];
}
