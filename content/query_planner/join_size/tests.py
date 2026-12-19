def check(left: int, right: int, left_values: int, right_values: int, expected: int) -> None:
    what = f"join_size({left}, {right}, {left_values}, {right_values})"
    check_equal(what, join_size(left, right, left_values, right_values), expected)


def test_orders_and_customers():
    check(1000, 100, 100, 100, 1000)


def test_not_every_customer_has_ordered():
    check(1000, 100, 40, 100, 1000)


def test_two_large_tables():
    check(1000000, 1000000, 10, 20, 50000000000)


def test_a_key_on_both_sides():
    check(500, 500, 500, 500, 500)
