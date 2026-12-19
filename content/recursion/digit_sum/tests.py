def check(n: int, expected: int) -> None:
    check_equal(f"digit_sum({n})", digit_sum(n), expected)


def test_one_digit():
    check(7, 7)


def test_two_digits():
    check(42, 6)


def test_four_digits():
    check(4825, 19)


def test_zero():
    check(0, 0)


def test_zeros_inside():
    check(1000203, 6)


def test_many_digits():
    check(999999999999999999, 162)
