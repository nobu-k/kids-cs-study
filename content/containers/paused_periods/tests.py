def check(work: list[int], quota: int, expected: int) -> None:
    check_equal(f"paused_periods({work}, {quota})", paused_periods(work, quota), expected)


def test_the_example():
    check([80, 10, 0, 60], 50, 2)


def test_exactly_the_quota():
    check([50, 50, 50], 50, 0)


def test_a_long_queue():
    check([200, 0, 0, 0, 0], 50, 3)


def test_nothing_to_do():
    check([0, 0], 50, 0)
