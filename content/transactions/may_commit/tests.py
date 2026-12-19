def check(began: int, writes: list[str], commits: list[tuple[int, str]], expected: bool) -> None:
    what = f"may_commit({began}, {writes}, {commits})"
    check_equal(what, may_commit(began, writes, commits), expected)


def test_somebody_was_faster():
    check(10, ["seat 12"], [(15, "seat 12")], False)


def test_another_item():
    check(10, ["seat 12"], [(15, "seat 13")], True)


def test_before_the_beginning():
    check(10, ["seat 12"], [(4, "seat 12"), (10, "seat 12")], True)


def test_one_of_several_items():
    check(10, ["a", "b", "c"], [(11, "x"), (12, "c")], False)


def test_only_reading():
    check(10, [], [(11, "x")], True)
