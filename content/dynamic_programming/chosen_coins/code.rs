/// Returns the fewest coins for `amount`, using the table from fewest_coins.
fn chosen_coins(
    coins: &[usize],
    mut amount: usize,
    fewest: &[Option<usize>],
) -> Option<Vec<usize>> {
    //: begin
    let mut result = Vec::new();
    while amount > 0 {
        let rest = fewest[amount]? - 1;
        let coin = *coins
            .iter()
            .find(|&&coin| coin <= amount && fewest[amount - coin] == Some(rest))?;
        result.push(coin);
        amount -= coin;
    }
    Some(result)
    //: end
}
