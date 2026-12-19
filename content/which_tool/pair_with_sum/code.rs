/// Returns two of the prices that add up to `amount`, the smaller one first.
fn pair_with_sum(prices: &[u32], amount: u32) -> Option<(u32, u32)> {
    //: begin
    let mut seen = HashSet::new();
    for &price in prices {
        if let Some(other) = amount.checked_sub(price)
            && seen.contains(&other)
        {
            return Some((price.min(other), price.max(other)));
        }
        seen.insert(price);
    }
    None
    //: end
}
