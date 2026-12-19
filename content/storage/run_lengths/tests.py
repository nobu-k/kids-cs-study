def check(column: list[str], expected: list[tuple[str, int]]) -> None:
    check_equal(f"run_lengths({column})", run_lengths(column), expected)


def test_three_runs():
    check(
        ["novel", "novel", "novel", "poem", "novel", "novel"],
        [("novel", 3), ("poem", 1), ("novel", 2)],
    )


def test_nothing_is_repeated():
    check(["a", "b", "a"], [("a", 1), ("b", 1), ("a", 1)])


def test_one_value():
    check(["x"], [("x", 1)])


def test_all_are_equal():
    check(["Japan", "Japan", "Japan", "Japan"], [("Japan", 4)])


def test_an_empty_column():
    check([], [])
