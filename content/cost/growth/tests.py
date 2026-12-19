def check(steps: int, doubled: int, expected: str) -> None:
    check_equal(f"growth({steps}, {doubled})", growth(steps, doubled), expected)


def test_constant():
    check(5, 5, "O(1)")


def test_logarithmic():
    check(10, 11, "O(log n)")
    check(60, 66, "O(log n)")


def test_linear():
    check(1000, 2000, "O(n)")
    check(10, 20, "O(n)")


def test_linear_with_some_steps_at_the_beginning():
    check(310, 610, "O(n)")


def test_quadratic():
    check(100, 400, "O(n²)")
    check(4950, 19900, "O(n²)")


def test_the_borders():
    check(100, 149, "O(log n)")
    check(100, 150, "O(n)")
    check(100, 299, "O(n)")
    check(100, 300, "O(n²)")
