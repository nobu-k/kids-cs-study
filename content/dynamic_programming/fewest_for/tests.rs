#[track_caller]
fn check(coins: &[usize], amount: usize, fewest: &[Option<usize>], expected: Option<usize>) {
    check_equal(
        &format!("fewest_for(&{coins:?}, {amount}, &{fewest:?})"),
        fewest_for(coins, amount, fewest),
        expected,
    );
}

fn test_the_example() {
    check(&[1, 3, 4], 6, &[0, 1, 2, 1, 1, 2].map(Some), Some(2));
}

fn test_a_single_coin_is_enough() {
    check(&[1, 3, 4], 3, &[0, 1, 2].map(Some), Some(1));
}

fn test_the_order_of_the_coins_does_not_matter() {
    check(&[4, 1, 3], 6, &[0, 1, 2, 1, 1, 2].map(Some), Some(2));
}

fn test_all_coins_are_too_large() {
    check(&[3, 5], 2, &[Some(0), None], None);
}

fn test_the_rest_is_impossible() {
    let fewest = [Some(0), None, None, Some(1), None, Some(1), Some(2), None];
    check(&[3, 5], 4, &fewest[..4], None);
    check(&[3, 5], 8, &fewest, Some(2));
}

fn main() {
    run_tests![
        test_the_example,
        test_a_single_coin_is_enough,
        test_the_order_of_the_coins_does_not_matter,
        test_all_coins_are_too_large,
        test_the_rest_is_impossible,
    ];
}
