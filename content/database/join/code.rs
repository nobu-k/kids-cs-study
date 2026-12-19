/// Returns the name of the customer and the price for each order.
fn join(customers: &[Customer], orders: &[Order]) -> Vec<(&'static str, u32)> {
    //: begin
    let names: HashMap<u32, &str> = customers.iter().map(|row| (row.id, row.name)).collect();
    let mut result = Vec::new();
    for order in orders {
        if let Some(name) = names.get(&order.customer) {
            result.push((*name, order.price));
        }
    }
    result
    //: end
}
