def check(disks: list[list[int] | None], expected: list[int]) -> None:
    check_equal(f"rebuild({disks})", rebuild(disks), expected)


def test_the_disk_in_the_middle():
    check([[0, 1, 1, 0], None, [1, 0, 1, 0]], [1, 1, 0, 0])


def test_the_first_disk():
    check([None, [68, 69, 70], [1, 2, 3], [4, 5, 6]], [65, 66, 67])


def test_the_parity_itself():
    check([[5, 6], [1, 1], None], [4, 7])


def test_two_disks_are_copies():
    check([None, [9, 8]], [9, 8])
