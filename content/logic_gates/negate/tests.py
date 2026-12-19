def test_five():
    check_equal("negate([1, 0, 1, 0])", negate([1, 0, 1, 0]), [1, 1, 0, 1])


def test_zero():
    check_equal("negate([0, 0, 0, 0])", negate([0, 0, 0, 0]), [0, 0, 0, 0])


def test_subtract():
    for a, b in [(9, 4), (200, 13), (7, 7)]:
        result = add_numbers(to_bits(a, 8), negate(to_bits(b, 8)))
        check_equal(f"the bits of {a} + (-{b})", result, to_bits(a - b, 8))
