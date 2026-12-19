def check(text: str, expected: dict[str, int]) -> None:
    check_equal(f"count_letters({text!r})", count_letters(text), expected)


def test_the_example():
    check("abracadabra", {"a": 5, "b": 2, "r": 2, "c": 1, "d": 1})


def test_spaces_and_capital_letters():
    check("Oh no, no!", {"O": 1, "h": 1, " ": 2, "n": 2, "o": 2, ",": 1, "!": 1})


def test_a_single_letter():
    check("z", {"z": 1})


def test_an_empty_text():
    check("", {})
