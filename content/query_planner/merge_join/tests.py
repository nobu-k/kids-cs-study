def check(customers: list[int], orders: list[int], expected: list[tuple[int, int]]) -> None:
    check_equal(f"merge_join({customers}, {orders})", merge_join(customers, orders), expected)


def test_the_example():
    check([1, 2, 4], [1, 1, 3, 4, 4, 5], [(0, 0), (0, 1), (2, 3), (2, 4)])


def test_nobody_has_ordered():
    check([1, 2], [], [])


def test_orders_without_a_customer():
    check([5], [1, 2, 9], [])


def test_one_order_each():
    check([1, 2, 3], [1, 2, 3], [(0, 0), (1, 1), (2, 2)])
