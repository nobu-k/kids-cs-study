def check(disks: list[list[int]], expected: list[int]) -> None:
    check_equal(f"parity({disks})", parity(disks), expected)


def test_single_bits():
    check([[0, 1, 1, 0], [1, 1, 0, 0]], [1, 0, 1, 0])


def test_whole_bytes():
    check([[65, 66, 67], [68, 69, 70], [1, 2, 3]], [4, 5, 6])


def test_one_disk():
    check([[7, 8]], [7, 8])


def test_two_equal_disks():
    check([[5, 6], [5, 6]], [0, 0])
