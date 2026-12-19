def check(sizes: list[int], shrink: list[list[int]], expected: list[int]) -> None:
    check_equal(f"best_order({sizes}, {shrink})", best_order(sizes, shrink), expected)


def test_orders_products_and_a_customer():
    check([1000000, 1000, 1], [[1, 1000, 100000], [1000, 1, 1], [100000, 1, 1]], [0, 2, 1])


def test_two_tables():
    check([10, 20], [[1, 10], [10, 1]], [0, 1])


def test_a_chain_of_four_tables():
    check(
        [1000, 1000, 1000, 10],
        [[1, 1000, 1, 1], [1000, 1, 1000, 1], [1, 1000, 1, 1000], [1, 1, 1000, 1]],
        [2, 3, 1, 0],
    )


def test_one_table():
    check([5], [[1]], [0])
