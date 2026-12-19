def check(phases, expected):
    check_equal(f"total_time({phases})", total_time(phases), expected)


def test_the_example():
    check([[4, 2, 8], [6, 3, 2]], 14)


def test_equal_work():
    check([[5, 5], [5, 5]], 10)


def test_one_slow_thread():
    check([[1, 1, 1, 100]], 100)


def test_nothing_to_do():
    check([], 0)
