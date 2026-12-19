def test_the_example():
    check_equal("build_index(orders)", dict(build_index(some_orders())), {2: [0, 2], 1: [1, 4], 3: [3]})


def test_an_empty_table():
    check_equal("build_index([])", dict(build_index([])), {})


def test_the_same_answers():
    orders = some_orders()
    index = build_index(orders)
    for customer in (1, 2, 3, 8):
        result = fast_orders_of(orders, index, customer)
        check_equal(f"fast_orders_of(orders, index, {customer})", result, orders_of(orders, customer))


def test_many_questions():
    orders = [Order(i * 7919 % 20000, i) for i in range(100000)]

    def ask() -> None:
        index = build_index(orders)
        for customer in range(20000):
            fast_orders_of(orders, index, customer)

    check_fast("asking 20000 questions about 100000 orders", ask)
