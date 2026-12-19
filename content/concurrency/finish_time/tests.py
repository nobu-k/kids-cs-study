def check(tasks: list[int], workers: int, expected: int) -> None:
    check_equal(f"finish_time({tasks}, {workers})", finish_time(tasks, workers), expected)


def test_one_worker():
    check([3, 2, 4, 1, 2], 1, 12)


def test_two_workers():
    check([3, 2, 4, 1, 2], 2, 6)


def test_more_workers_than_tasks():
    check([3, 2, 4], 10, 4)


def test_a_long_task():
    check([1, 1, 1, 1, 8], 4, 9)
    check([8, 1, 1, 1, 1], 4, 8)
