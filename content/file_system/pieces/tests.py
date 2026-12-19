def check(position: int, length: int, size: int, expected: list[tuple[int, int, int]]) -> None:
    check_equal(f"pieces({position}, {length}, {size})", pieces(position, length, size), expected)


def test_two_blocks():
    check(6, 10, 8, [(0, 6, 2), (1, 0, 8)])


def test_inside_of_one_block():
    check(17, 3, 8, [(2, 1, 3)])


def test_whole_blocks():
    check(8, 16, 8, [(1, 0, 8), (2, 0, 8)])


def test_a_long_part():
    check(5, 20, 8, [(0, 5, 3), (1, 0, 8), (2, 0, 8), (3, 0, 1)])


def test_nothing():
    check(5, 0, 8, [])
