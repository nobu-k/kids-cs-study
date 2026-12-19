def check(runs: list[list[int]], expected: list[int]) -> None:
    check_equal(f"merge_runs({runs})", merge_runs(runs), expected)


def test_three_runs():
    check([[2, 5, 8], [1, 4, 9], [3, 7]], [1, 2, 3, 4, 5, 7, 8, 9])


def test_equal_numbers():
    check([[1, 1, 2], [1, 2]], [1, 1, 1, 2, 2])


def test_an_empty_run():
    check([[], [3, 4], []], [3, 4])


def test_no_runs():
    check([], [])
