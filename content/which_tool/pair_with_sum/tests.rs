#[track_caller]
fn check(prices: &[u32], amount: u32, expected: Option<(u32, u32)>) {
    check_equal(
        &format!("pair_with_sum({prices:?}, {amount})"),
        pair_with_sum(prices, amount),
        expected,
    );
}

fn test_the_example() {
    check(&[12, 40, 18, 25, 7, 32], 50, Some((18, 32)));
}

fn test_the_smaller_price_comes_first() {
    check(&[30, 4, 10], 40, Some((10, 30)));
}

fn test_no_pair() {
    check(&[10, 20, 30], 45, None);
    check(&[], 10, None);
}

fn test_the_same_thing_cannot_be_bought_twice() {
    check(&[25, 10, 3], 50, None);
}

fn test_two_things_with_the_same_price() {
    check(&[25, 10, 25], 50, Some((25, 25)));
}

fn test_prices_above_the_amount() {
    check(&[70, 20, 90, 30], 50, Some((20, 30)));
}

fn test_many_prices() {
    let prices: Vec<u32> = scrambled(150_000).iter().map(|price| 2 * price).collect();
    check_fast("pair_with_sum with 150,000 prices", || {
        check_equal(
            "the pair in even prices for an odd amount",
            pair_with_sum(&prices, 150_001),
            None,
        );
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_the_smaller_price_comes_first,
        test_no_pair,
        test_the_same_thing_cannot_be_bought_twice,
        test_two_things_with_the_same_price,
        test_prices_above_the_amount,
        test_many_prices,
    ];
}
