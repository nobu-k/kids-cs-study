#[track_caller]
fn check(coins: &[usize], amount: usize, expected: &[Option<usize>]) {
    let what = format!("fewest_coins(&{coins:?}, {amount})");
    check_equal(&what, &fewest_coins(coins, amount)[..], expected);
}

const TABLE: [Option<usize>; 7] = [
    Some(0),
    Some(1),
    Some(2),
    Some(1),
    Some(1),
    Some(2),
    Some(2),
];

fn test_the_example() {
    check(&[1, 3, 4], 6, &TABLE);
}

fn test_the_order_of_the_coins_does_not_matter() {
    check(&[4, 1, 3], 6, &TABLE);
}

fn test_impossible_amounts() {
    check(&[3, 5], 5, &[Some(0), None, None, Some(1), None, Some(1)]);
}

fn test_nothing_to_pay() {
    check(&[1, 2], 0, &[Some(0)]);
}

fn test_no_coins() {
    check(&[], 2, &[Some(0), None, None]);
}

fn test_a_large_amount() {
    let table = fewest_coins(&[1, 5, 10, 25, 50], 1999);
    check_equal(
        "the fewest of the coins 1, 5, 10, 25, 50 for 1999",
        table[1999],
        Some(46),
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_the_order_of_the_coins_does_not_matter,
        test_impossible_amounts,
        test_nothing_to_pay,
        test_no_coins,
        test_a_large_amount,
    ];
}
