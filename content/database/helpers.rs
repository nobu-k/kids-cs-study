//: include ../shared/check_fast.rs

/// Creates a small table.
fn some_orders() -> Vec<Order> {
    let rows = [(2, 30), (1, 12), (2, 7), (3, 99), (1, 5)];
    let order = |(customer, price)| Order { customer, price };
    rows.into_iter().map(order).collect()
}
