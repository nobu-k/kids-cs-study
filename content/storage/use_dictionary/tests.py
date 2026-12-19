def check(column: list[str], expected: tuple[list[str], list[int]]) -> None:
    check_equal(f"use_dictionary({column})", use_dictionary(column), expected)


def test_three_genres():
    check(
        ["novel", "science fiction", "novel", "poem", "science fiction"],
        (["novel", "science fiction", "poem"], [0, 1, 0, 2, 1]),
    )


def test_all_are_equal():
    check(["x", "x", "x"], (["x"], [0, 0, 0]))


def test_all_are_different():
    check(["c", "a", "b"], (["c", "a", "b"], [0, 1, 2]))


def test_an_empty_column():
    check([], ([], []))
