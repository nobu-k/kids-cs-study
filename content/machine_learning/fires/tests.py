def check(inputs: list[float], expected: int) -> None:
    check_equal(f"fires([2, 3, -5], -1, {inputs})", fires([2, 3, -5], -1, inputs), expected)


def test_a_sunny_day():
    check([1, 0, 0], 1)


def test_rain():
    check([0, 0, 1], 0)
    check([1, 1, 1], 0)


def test_nothing_at_all():
    check([0, 0, 0], 0)


def test_exactly_zero_is_not_enough():
    check_equal("fires([1, 1], -2, [1, 1])", fires([1, 1], -2, [1, 1]), 0)
