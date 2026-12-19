def check(a: int, b: int, count: int, expected: int) -> None:
    result = add_numbers(to_bits(a, count), to_bits(b, count))
    check_equal(f"the bits of {a} + {b}", result, to_bits(expected, count))


def test_without_a_carry():
    check(5, 2, 4, 7)


def test_with_carries():
    check(3, 1, 4, 4)
    check(5, 7, 4, 12)
    check(85, 91, 8, 176)


def test_the_result_does_not_fit():
    check(15, 1, 4, 0)
    check(200, 100, 8, 44)
