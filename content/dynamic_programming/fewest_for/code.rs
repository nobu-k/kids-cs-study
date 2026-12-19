/// Returns the fewest coins for `amount`, or `None` if it is impossible. `fewest` has
/// the answers for all smaller amounts, beginning with 0.
fn fewest_for(coins: &[usize], amount: usize, fewest: &[Option<usize>]) -> Option<usize> {
    //: begin
    let mut best = None;
    for &coin in coins {
        if coin <= amount
            && let Some(count) = fewest[amount - coin]
            && best.is_none_or(|best| count + 1 < best)
        {
            best = Some(count + 1);
        }
    }
    best
    //: end
}
