def check(a: int, b: int, expected: int) -> None:
    check_equal(f"gcd({a}, {b})", gcd(a, b), expected)


def test_one_number_divides_the_other():
    check(12, 4, 4)


def test_a_common_divisor():
    check(18, 12, 6)
    check(12, 18, 6)


def test_no_common_divisor():
    check(9, 8, 1)


def test_zero():
    check(7, 0, 7)
    check(0, 7, 7)


def test_large_numbers():
    check(1071, 462, 21)
