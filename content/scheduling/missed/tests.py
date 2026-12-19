def check(tasks: list[tuple[int, int]], expected: int) -> None:
    check_equal(f"missed({tasks})", missed(tasks), expected)


def test_everything_in_time():
    check([(4, 10), (2, 3), (3, 6)], 0)


def test_exactly_in_time():
    check([(5, 5), (5, 10)], 0)


def test_too_much_work():
    check([(5, 4), (1, 5), (1, 20)], 2)


def test_nothing_to_do():
    check([], 0)
