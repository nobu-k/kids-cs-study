/// Returns all orders of this customer.
fn orders_of(orders: &[Order], customer: u32) -> Vec<Order> {
    //: begin
    let of_customer = orders.iter().filter(|order| order.customer == customer);
    of_customer.copied().collect()
    //: end
}
