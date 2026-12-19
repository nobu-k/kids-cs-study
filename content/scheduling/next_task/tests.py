def check(tasks: list[tuple[int, int]], expected: int) -> None:
    check_equal(f"next_task({tasks})", next_task(tasks), expected)


def test_the_example():
    check([(5, 0), (4, 12), (1, 60)], 2)


def test_nobody_has_waited():
    check([(1, 0), (9, 0), (3, 0)], 1)


def test_several_are_equal():
    check([(2, 10), (3, 0), (3, 5)], 0)


def test_almost_old_enough():
    check([(5, 0), (1, 49)], 0)
