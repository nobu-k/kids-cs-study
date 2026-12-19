def check(waits: dict[int, int], expected: int | None) -> None:
    check_equal(f"find_victim({waits})", find_victim(waits), expected)


def test_a_circle_of_two():
    check({1: 2, 2: 1, 3: 1}, 2)


def test_a_circle_of_three():
    check({4: 7, 7: 5, 5: 4}, 7)


def test_only_waiting():
    check({1: 2, 2: 3}, None)


def test_nobody_waits():
    check({}, None)


def test_two_circles():
    check({1: 2, 2: 1, 5: 6, 6: 5, 9: 1}, 6)
