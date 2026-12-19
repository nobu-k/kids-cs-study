def check(previous: list[int], letter: str, word: str, expected: list[int]) -> None:
    what = f"next_row({previous}, {letter!r}, {word!r})"
    check_equal(what, next_row(previous, letter, word), expected)


def test_the_first_letter():
    check([0, 1, 2, 3, 4], "p", "lane", [1, 1, 2, 3, 4])


def test_equal_letters():
    check([1, 1, 2, 3, 4], "l", "lane", [2, 1, 2, 3, 4])
    check([2, 1, 2, 3, 4], "a", "lane", [3, 2, 1, 2, 3])


def test_the_last_letter():
    check([3, 2, 1, 2, 3], "n", "lane", [4, 3, 2, 1, 2])


def test_the_same_word():
    check([0, 1, 2], "n", "no", [1, 0, 1])
    check([1, 0, 1], "o", "no", [2, 1, 0])


def test_an_empty_word():
    check([0], "x", "", [1])
