#[track_caller]
fn check(customer: u32, prices: &[u32]) {
    let orders = some_orders();
    let expected = prices.iter().map(|&price| Order { customer, price });
    let what = format!("orders_of(&orders, {customer})");
    check_equal(&what, orders_of(&orders, customer), expected.collect());
}

fn test_two_orders() {
    check(2, &[30, 7]);
}

fn test_one_order() {
    check(3, &[99]);
}

fn test_no_orders() {
    check(8, &[]);
    check_equal("orders_of(&[], 1)", orders_of(&[], 1), vec![]);
}

fn main() {
    run_tests![test_two_orders, test_one_order, test_no_orders];
}
