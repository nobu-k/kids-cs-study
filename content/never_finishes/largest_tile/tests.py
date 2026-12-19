def check(width: int, height: int, expected: int) -> None:
    check_equal(f"largest_tile({width}, {height})", largest_tile(width, height), expected)


def test_small_floor():
    check(12, 8, 4)


def test_the_example():
    check(1071, 462, 21)


def test_higher_than_wide():
    check(8, 12, 4)


def test_a_square():
    check(7, 7, 7)


def test_one_tile_high():
    check(30, 10, 10)


def test_nothing_in_common():
    check(9, 8, 1)


def floor_with(digits: int) -> int:
    """The answer is 6, and nothing between 6 and the height divides both sides."""
    size = 10 ** (digits - 1)
    return largest_tile(6 * size, 6 * (size - 1))


def test_many_digits():
    check_finishes("digits", [4, 5, 6, 7, 19], floor_with, 6)
