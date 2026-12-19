def check(newer: list[Row], older: list[tuple[str, str]], expected: list[Row]) -> None:
    check_equal(f"merge({newer}, {older})", merge(newer, older), expected)


def test_the_example():
    check(
        [("bee", "7"), ("dog", None)],
        [("ant", "6"), ("bee", "6"), ("cow", "4"), ("dog", "4")],
        [("ant", "6"), ("bee", "7"), ("cow", "4"), ("dog", None)],
    )


def test_different_keys():
    check(
        [("b", "1"), ("d", "1")],
        [("a", "2"), ("c", "2")],
        [("a", "2"), ("b", "1"), ("c", "2"), ("d", "1")],
    )


def test_the_same_keys():
    check([("a", "1"), ("b", "1")], [("a", "2"), ("b", "2")], [("a", "1"), ("b", "1")])


def test_one_table_is_empty():
    check([("a", "1")], [], [("a", "1")])
    check([], [("b", "2")], [("b", "2")])
