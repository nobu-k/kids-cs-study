/// Returns the fewest coins for each amount from 0 to `amount`; `None` if it is impossible.
fn fewest_coins(coins: &[usize], amount: usize) -> Vec<Option<usize>> {
    //: begin
    let mut fewest = vec![Some(0)];
    for current in 1..=amount {
        let best = coins
            .iter()
            .filter(|&&coin| coin <= current)
            .filter_map(|&coin| fewest[current - coin])
            .min();
        fewest.push(best.map(|count| count + 1));
    }
    fewest
    //: end
}
