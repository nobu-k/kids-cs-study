def check(bits: list[bool], key: str, expected: bool) -> None:
    check_equal(f"may_contain({bits}, {key!r})", may_contain(bits, key), expected)


def test_keys_that_were_added():
    check([True, True, False, False, True, True, True, True, False, False], "ant", True)
    check([True, True, False, False, True, True, True, True, False, False], "bee", True)


def test_certainly_not():
    check([True, True, False, False, True, True, True, True, False, False], "hen", False)
    check([True, True, False, False, True, True, True, True, False, False], "dog", False)
    check([True, True, False, False, True, True, True, True, False, False], "cat", False)


def test_a_wrong_maybe():
    check([True, True, False, False, True, True, True, True, False, False], "cow", True)


def test_an_empty_filter():
    check([False, False, False, False, False, False, False, False, False, False], "ant", False)
