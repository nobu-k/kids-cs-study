def check(first: list[int], second: list[int], expected: bool) -> None:
    check_equal(f"happened_before({first}, {second})", happened_before(first, second), expected)


def test_before():
    check([2, 1, 0], [2, 3, 1], True)
    check([0, 0, 0], [0, 0, 1], True)


def test_after():
    check([2, 3, 1], [2, 1, 0], False)


def test_neither():
    check([2, 3, 1], [3, 0, 0], False)
    check([3, 0, 0], [2, 3, 1], False)


def test_the_same_event():
    check([1, 2, 3], [1, 2, 3], False)
