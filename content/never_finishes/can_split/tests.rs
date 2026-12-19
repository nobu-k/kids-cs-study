#[track_caller]
fn check(values: &[u64], expected: bool) {
    check_equal(
        &format!("can_split(&{values:?})"),
        can_split(values),
        expected,
    );
}

fn test_two_and_two() {
    check(&[2, 3, 7, 8], true);
}

fn test_one_against_all() {
    check(&[9, 2, 3, 4], true);
}

fn test_odd_total() {
    check(&[2, 3, 4], false);
}

fn test_not_possible() {
    check(&[2, 2, 5, 5, 8], false);
}

fn test_no_coins() {
    check(&[], true);
}

fn test_one_coin() {
    check(&[4], false);
}

/// All values are even, but half of the total is odd. So it is not possible.
fn collection(coins: usize) -> bool {
    let mut values: Vec<u64> = (0..coins as u64).map(|i| 2 * (i * 7 % 19 + 1)).collect();
    if values.iter().sum::<u64>() % 4 == 0 {
        values[0] += 2;
    }
    can_split(&values)
}

fn test_60_coins() {
    check_finishes("coins", &[20, 22, 24, 26, 60], collection, false);
}

fn main() {
    run_tests![
        test_two_and_two,
        test_one_against_all,
        test_odd_total,
        test_not_possible,
        test_no_coins,
        test_one_coin,
        test_60_coins,
    ];
}
