fn customer(id: u32, name: &'static str) -> Customer {
    Customer { id, name }
}

fn order(customer: u32, price: u32) -> Order {
    Order { customer, price }
}

fn test_the_example() {
    let customers = [customer(1, "Ana"), customer(2, "Ben")];
    let orders = [order(2, 30), order(1, 12), order(2, 7)];
    let expected = vec![("Ben", 30), ("Ana", 12), ("Ben", 7)];
    check_equal(
        "join(&customers, &orders)",
        join(&customers, &orders),
        expected,
    );
}

fn test_an_unknown_customer() {
    let result = join(&[customer(1, "Ana")], &[order(1, 5), order(9, 100)]);
    let what = "join with an order of the unknown customer 9";
    check_equal(what, result, vec![("Ana", 5)]);
}

fn test_a_customer_without_orders() {
    let customers = [customer(1, "Ana"), customer(2, "Ben")];
    let result = join(&customers, &[order(2, 5)]);
    check_equal("join, and Ana has no orders", result, vec![("Ben", 5)]);
}

fn test_large_tables() {
    let customers: Vec<Customer> = (0..60000).map(|i| customer(i, "Ana")).collect();
    let orders: Vec<Order> = (0..60000).map(|i| order(i * 7919 % 60000, i)).collect();
    check_fast("joining 60000 orders with 60000 customers", || {
        join(&customers, &orders);
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_an_unknown_customer,
        test_a_customer_without_orders,
        test_large_tables,
    ];
}
