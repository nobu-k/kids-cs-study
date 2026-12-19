#[track_caller]
fn check(coins: &[usize], amount: usize, expected: Option<&[usize]>) {
    let table = fewest_coins(coins, amount);
    let what = format!("chosen_coins(&{coins:?}, {amount}, &{table:?})");
    let expected = expected.map(|coins| coins.to_vec());
    check_equal(&what, chosen_coins(coins, amount, &table), expected);
}

fn test_the_example() {
    check(&[1, 3, 4], 6, Some(&[3, 3]));
}

fn test_a_single_coin() {
    check(&[1, 3, 4], 4, Some(&[4]));
}

fn test_different_coins() {
    check(&[1, 5, 10], 17, Some(&[1, 1, 5, 10]));
    check(&[10, 5, 1], 17, Some(&[10, 5, 1, 1]));
}

fn test_nothing_to_pay() {
    check(&[1, 2], 0, Some(&[]));
}

fn test_an_impossible_amount() {
    check(&[3, 5], 7, None);
}

fn test_an_amount_below_an_impossible_one() {
    check(&[4, 6], 14, Some(&[4, 4, 6]));
}

fn main() {
    run_tests![
        test_the_example,
        test_a_single_coin,
        test_different_coins,
        test_nothing_to_pay,
        test_an_impossible_amount,
        test_an_amount_below_an_impossible_one,
    ];
}
