def check(count: int, expected: int) -> None:
    check_equal(f"count_moves({count})", count_moves(count), expected)


def test_no_disks():
    check(0, 0)


def test_small_towers():
    check(1, 1)
    check(2, 3)
    check(3, 7)


def test_ten_disks():
    check(10, 1023)


def test_the_tower_of_the_legend():
    check(64, 18446744073709551615)
