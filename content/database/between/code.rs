/// Returns the prices from `low` to `high`. The prices are sorted.
fn between(prices: &[u32], low: u32, high: u32) -> &[u32] {
    //: begin
    let start = prices.partition_point(|&price| price < low);
    let end = prices.partition_point(|&price| price <= high);
    &prices[start..end]
    //: end
}
