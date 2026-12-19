/// Returns the fewest coins for `amount`, or `None` if it is impossible. `memo` has the
/// answers that are known already. It begins with the answer for 0.
fn fewest_with_memo(
    coins: &[usize],
    amount: usize,
    memo: &mut HashMap<usize, Option<usize>>,
) -> Option<usize> {
    //: begin
    if let Some(&known) = memo.get(&amount) {
        return known;
    }
    let mut best = None;
    for &coin in coins {
        if coin <= amount
            && let Some(rest) = fewest_with_memo(coins, amount - coin, memo)
            && best.is_none_or(|best| rest + 1 < best)
        {
            best = Some(rest + 1);
        }
    }
    memo.insert(amount, best);
    best
    //: end
}
