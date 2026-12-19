def check(
    letter_a: str, letter_b: str, diagonal: int, above: int, left: int, expected: int
) -> None:
    what = f"fewest_changes({letter_a!r}, {letter_b!r}, {diagonal}, {above}, {left})"
    check_equal(what, fewest_changes(letter_a, letter_b, diagonal, above, left), expected)


def test_equal_letters():
    check("a", "a", 2, 3, 3, 2)


def test_replace():
    check("h", "m", 0, 1, 1, 1)


def test_delete():
    check("p", "l", 4, 2, 3, 3)


def test_insert():
    # From "plan" to "lane".
    check("n", "e", 2, 3, 1, 2)
