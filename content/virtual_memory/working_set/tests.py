def check(pages: list[int], window: int, expected: int) -> None:
    check_equal(f"working_set({pages}, {window})", working_set(pages, window), expected)


def test_two_phases():
    check([1, 2, 1, 2, 1, 7, 8, 9, 7, 8, 9], 4, 4)


def test_always_the_same_page():
    check([3, 3, 3, 3], 2, 1)


def test_a_long_way():
    check([1, 2, 3, 4, 5, 6], 3, 3)


def test_fewer_accesses_than_the_window():
    check([1, 2], 10, 2)


def test_nothing():
    check([], 3, 0)
