/// The positions of the orders of each customer.
type Index = HashMap<u32, Vec<usize>>;

/// Returns all orders of this customer, without reading the others.
fn fast_orders_of(orders: &[Order], index: &Index, customer: u32) -> Vec<Order> {
    let positions = index.get(&customer).map_or(&[][..], Vec::as_slice);
    positions.iter().map(|&position| orders[position]).collect()
}

/// Returns the positions of the orders of each customer.
fn build_index(orders: &[Order]) -> Index {
    //: begin
    let mut index = Index::new();
    for (position, order) in orders.iter().enumerate() {
        index.entry(order.customer).or_default().push(position);
    }
    index
    //: end
}
