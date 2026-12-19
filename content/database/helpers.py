# Functions used by the tests.
#: include ../shared/check_fast.py


def some_orders() -> list[Order]:
    """Creates a small table."""
    return [Order(2, 30), Order(1, 12), Order(2, 7), Order(3, 99), Order(1, 5)]
