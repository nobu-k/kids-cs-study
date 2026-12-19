def check(x: float, y: float, expected: int) -> None:
    check_equal(f"exactly_one({x}, {y})", exactly_one(x, y), expected)


def test_equal_inputs():
    check(0, 0, 0)
    check(1, 1, 0)


def test_different_inputs():
    check(0, 1, 1)
    check(1, 0, 1)
