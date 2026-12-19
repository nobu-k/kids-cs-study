def test_two_orders():
    check_equal("orders_of(orders, 2)", orders_of(some_orders(), 2), [Order(2, 30), Order(2, 7)])


def test_one_order():
    check_equal("orders_of(orders, 3)", orders_of(some_orders(), 3), [Order(3, 99)])


def test_no_orders():
    check_equal("orders_of(orders, 8)", orders_of(some_orders(), 8), [])
    check_equal("orders_of([], 1)", orders_of([], 1), [])
