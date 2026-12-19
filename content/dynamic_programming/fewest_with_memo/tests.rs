#[track_caller]
fn check(coins: &[usize], amount: usize, expected: Option<usize>) {
    let mut memo = HashMap::from([(0, Some(0))]);
    check_equal(
        &format!("fewest_with_memo(&{coins:?}, {amount}, &mut {memo:?})"),
        fewest_with_memo(coins, amount, &mut memo),
        expected,
    );
}

fn test_the_example() {
    check(&[1, 3, 4], 6, Some(2));
}

fn test_the_order_of_the_coins_does_not_matter() {
    check(&[4, 1, 3], 6, Some(2));
}

fn test_nothing_to_pay() {
    check(&[1, 2], 0, Some(0));
}

fn test_impossible_amounts() {
    check(&[3, 5], 4, None);
    check(&[3, 5], 7, None);
    check(&[], 2, None);
}

fn test_the_answers_are_in_the_memo() {
    let mut memo = HashMap::from([(0, Some(0))]);
    fewest_with_memo(&[1, 3, 4], 6, &mut memo);
    let mut answers: Vec<(usize, Option<usize>)> = memo.into_iter().collect();
    answers.sort();
    let expected = [0, 1, 2, 1, 1, 2, 2].map(Some);
    let expected: Vec<(usize, Option<usize>)> = expected.into_iter().enumerate().collect();
    check_equal("the memo after the amount 6", answers, expected);
}

fn test_an_amount_of_300() {
    check_finishes(
        "cents",
        &[36, 42, 48, 54, 300],
        |amount| {
            let mut memo = HashMap::from([(0, Some(0))]);
            fewest_with_memo(&[1, 5, 10, 25, 50], amount, &mut memo)
        },
        Some(6),
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_the_order_of_the_coins_does_not_matter,
        test_nothing_to_pay,
        test_impossible_amounts,
        test_the_answers_are_in_the_memo,
        test_an_amount_of_300,
    ];
}
