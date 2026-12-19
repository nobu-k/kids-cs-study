fn test_the_example() {
    let expected = Index::from([(2, vec![0, 2]), (1, vec![1, 4]), (3, vec![3])]);
    check_equal(
        "build_index(&orders)",
        build_index(&some_orders()),
        expected,
    );
}

fn test_an_empty_table() {
    check_equal("build_index(&[])", build_index(&[]), Index::new());
}

fn test_the_same_answers() {
    let orders = some_orders();
    let index = build_index(&orders);
    for customer in [1, 2, 3, 8] {
        let result = fast_orders_of(&orders, &index, customer);
        let what = format!("fast_orders_of(&orders, &index, {customer})");
        check_equal(&what, result, orders_of(&orders, customer));
    }
}

fn test_many_questions() {
    let order = |price: u32| Order {
        customer: price * 7919 % 20000,
        price,
    };
    let orders: Vec<Order> = (0..100000).map(order).collect();
    check_fast("asking 20000 questions about 100000 orders", || {
        let index = build_index(&orders);
        for customer in 0..20000 {
            fast_orders_of(&orders, &index, customer);
        }
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_an_empty_table,
        test_the_same_answers,
        test_many_questions,
    ];
}
