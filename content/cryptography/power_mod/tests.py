def check(base: int, exponent: int, modulus: int, expected: int) -> None:
    check_equal(f"power_mod({base}, {exponent}, {modulus})", power_mod(base, exponent, modulus), expected)


def test_small_numbers():
    check(3, 13, 7, 3)
    check(2, 10, 1000, 24)


def test_exponent_zero():
    check(5, 0, 7, 1)


def test_a_large_exponent():
    check(5, 1000, 23, 9)
    check(3, 1_000_000_006, 1_000_000_007, 1)
    check(2, 1_000_000_000_000, 1_000_003, 16)
