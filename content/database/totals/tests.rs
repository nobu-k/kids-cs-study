fn test_the_example() {
    let expected = BTreeMap::from([(1, 17), (2, 37), (3, 99)]);
    check_equal("totals(&orders)", totals(&some_orders()), expected);
}

fn test_a_single_customer() {
    let orders = [1, 2].map(|price| Order { customer: 5, price });
    check_equal(
        "totals of two orders of customer 5",
        totals(&orders),
        BTreeMap::from([(5, 3)]),
    );
}

fn test_no_orders() {
    check_equal("totals(&[])", totals(&[]), BTreeMap::new());
}

fn main() {
    run_tests![test_the_example, test_a_single_customer, test_no_orders];
}
