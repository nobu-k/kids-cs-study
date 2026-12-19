def check(direct: list[int], indirect: list[int], index: int, expected: int | None) -> None:
    what = f"find_block({direct}, {indirect}, {index})"
    check_equal(what, find_block(direct, indirect, index), expected)


def test_in_the_inode():
    check([17, 18, 25], [31, 32, 40, 41], 1, 18)


def test_in_the_second_table():
    check([17, 18, 25], [31, 32, 40, 41], 3, 31)
    check([17, 18, 25], [31, 32, 40, 41], 6, 41)


def test_after_the_end():
    check([17, 18, 25], [31, 32, 40, 41], 7, None)


def test_a_short_file():
    check([17], [], 0, 17)
    check([17], [], 1, None)
