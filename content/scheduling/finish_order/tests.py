def check(times: list[int], expected: list[int]) -> None:
    check_equal(f"finish_order({times})", finish_order(times), expected)


def test_short_tasks_first():
    check([10, 1, 1], [1, 2, 0])


def test_three_kinds_of_tasks():
    check([20, 3, 1, 5], [2, 1, 3, 0])


def test_all_are_equal():
    check([2, 2, 2], [0, 1, 2])


def test_turns_on_the_lowest_level():
    check([15, 8, 12], [1, 0, 2])


def test_no_tasks():
    check([], [])
