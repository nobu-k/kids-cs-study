def test_the_example():
    check_equal("totals(orders)", dict(totals(some_orders())), {2: 37, 1: 17, 3: 99})


def test_a_single_customer():
    check_equal("totals of two orders of customer 5", dict(totals([Order(5, 1), Order(5, 2)])), {5: 3})


def test_no_orders():
    check_equal("totals([])", dict(totals([])), {})
