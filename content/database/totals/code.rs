/// Returns the sum of the prices for each customer.
fn totals(orders: &[Order]) -> BTreeMap<u32, u32> {
    //: begin
    let mut result = BTreeMap::new();
    for order in orders {
        *result.entry(order.customer).or_insert(0) += order.price;
    }
    result
    //: end
}
