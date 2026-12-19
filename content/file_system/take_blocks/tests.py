def check(used: list[bool], count: int, expected: list[int] | None) -> None:
    check_equal(f"take_blocks({used}, {count})", take_blocks(used, count), expected)


def test_three_blocks():
    check([True, True, False, True, False, False, True, False], 3, [2, 4, 5])


def test_exactly_enough():
    check([False, True, False], 2, [0, 2])


def test_not_enough():
    check([False, True, False], 3, None)


def test_an_empty_file():
    check([True], 0, [])
