def check(base: int, exponent: int, expected: int) -> None:
    check_equal(f"power({base}, {exponent})", power(base, exponent), expected)


def test_even_exponent():
    check(3, 4, 81)


def test_odd_exponent():
    check(3, 5, 243)


def test_exponent_one():
    check(7, 1, 7)


def test_exponent_zero():
    check(7, 0, 1)


def test_base_zero():
    check(0, 3, 0)


def test_larger_numbers():
    check(2, 30, 1073741824)
    check(3, 20, 3486784401)


def test_exponent_of_a_million():
    check(1, 1000000, 1)
