def check(
    table: list[tuple[str, str]],
    index: list[tuple[str, int]],
    step: int,
    key: str,
    expected: str | None,
) -> None:
    what = f"find_in_table({table}, {index}, {step}, {key!r})"
    check_equal(what, find_in_table(table, index, step, key), expected)


def test_in_the_middle_of_a_block():
    check(
        [("ant", "6"), ("bee", "6"), ("cat", "4"), ("cow", "4"), ("dog", "4"), ("eel", "0")],
        [("ant", 0), ("cow", 3)],
        3,
        "dog",
        "4",
    )


def test_the_first_key_of_a_block():
    check([("ant", "6"), ("bee", "6"), ("cat", "4")], [("ant", 0), ("cat", 2)], 2, "cat", "4")


def test_between_two_keys():
    check([("ant", "6"), ("bee", "6"), ("cat", "4")], [("ant", 0), ("cat", 2)], 2, "bug", None)


def test_before_the_first_key():
    check([("bee", "6"), ("cat", "4")], [("bee", 0)], 2, "ant", None)


def test_only_one_block_is_read():
    check([("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")], [("a", 0), ("b", 1)], 1, "d", None)
