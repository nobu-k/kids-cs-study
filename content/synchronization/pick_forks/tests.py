def check(philosopher: int, count: int, expected: tuple[int, int]) -> None:
    check_equal(f"pick_forks({philosopher}, {count})", pick_forks(philosopher, count), expected)


def test_the_first_ones():
    check(0, 5, (0, 1))
    check(1, 5, (1, 2))
    check(2, 5, (2, 3))


def test_the_last_one():
    check(4, 5, (0, 4))


def test_two_philosophers():
    check(0, 2, (0, 1))
    check(1, 2, (0, 1))
