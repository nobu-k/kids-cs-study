def test_the_example():
    customers = [Customer(1, "Ana"), Customer(2, "Ben")]
    orders = [Order(2, 30), Order(1, 12), Order(2, 7)]
    check_equal("join(customers, orders)", join(customers, orders), [("Ben", 30), ("Ana", 12), ("Ben", 7)])


def test_an_unknown_customer():
    result = join([Customer(1, "Ana")], [Order(1, 5), Order(9, 100)])
    check_equal("join with an order of the unknown customer 9", result, [("Ana", 5)])


def test_a_customer_without_orders():
    result = join([Customer(1, "Ana"), Customer(2, "Ben")], [Order(2, 5)])
    check_equal("join, and Ana has no orders", result, [("Ben", 5)])


def test_large_tables():
    customers = [Customer(i, "Ana") for i in range(20000)]
    orders = [Order(i * 7919 % 20000, i) for i in range(20000)]
    check_fast("joining 20000 orders with 20000 customers", lambda: join(customers, orders))
