def check(following: list[int | None], first: int, expected: list[int]) -> None:
    check_equal(f"follow_chain({following}, {first})", follow_chain(following, first), expected)


def test_four_blocks():
    check([None, None, 5, None, 3, 4], 2, [2, 5, 4, 3])


def test_one_block():
    check([None, None, 5, None, 3, 4], 0, [0])


def test_two_files_on_one_disk():
    check([2, 3, None, 4, None], 0, [0, 2])
    check([2, 3, None, 4, None], 1, [1, 3, 4])
