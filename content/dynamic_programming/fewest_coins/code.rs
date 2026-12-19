/// Returns the fewest coins for each amount from 0 to `amount`; `None` if it is impossible.
fn fewest_coins(coins: &[usize], amount: usize) -> Vec<Option<usize>> {
    //: begin
    let mut fewest = vec![Some(0)];
    for current in 1..=amount {
        fewest.push(fewest_for(coins, current, &fewest));
    }
    fewest
    //: end
}
