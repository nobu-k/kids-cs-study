def check(erased: list[int], used: list[bool], expected: int | None) -> None:
    check_equal(f"choose_block({erased}, {used})", choose_block(erased, used), expected)


def test_the_example():
    check([900, 12, 870, 35], [True, True, False, False], 3)


def test_several_are_equal():
    check([5, 3, 3], [False, False, False], 1)


def test_no_block_is_free():
    check([1, 2], [True, True], None)


def test_only_one_is_free():
    check([99, 1, 1], [False, True, True], 0)
