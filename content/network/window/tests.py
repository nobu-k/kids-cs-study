def check(confirmed: list[int], size: int, count: int, expected: list[int]) -> None:
    check_equal(f"window({confirmed}, {size}, {count})", window(confirmed, size, count), expected)


def test_at_the_beginning():
    check([], 4, 9, [0, 1, 2, 3])


def test_the_example():
    check([0, 1, 3], 4, 9, [2, 4, 5])


def test_the_window_moves_far():
    check([0, 1, 3, 4, 5, 2], 4, 9, [6, 7, 8])


def test_the_end():
    check([0, 1, 2], 4, 5, [3, 4])
    check([0, 1, 2], 4, 3, [])
