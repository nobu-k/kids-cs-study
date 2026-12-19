def check(key: int, expected: bool) -> None:
    check_equal(f"contains({text_of(example())}, {key})", contains(example(), key), expected)


def test_in_the_root():
    check(20, True)
    check(50, True)


def test_in_the_leaves():
    check(5, True)
    check(35, True)
    check(70, True)


def test_not_in_the_tree():
    for key in (1, 15, 45, 55, 99):
        check(key, False)
