def check(text: str, expected: list[str]) -> None:
    check_equal(f"split_words({text!r})", split_words(text), expected)


def test_the_example():
    check("2 * (3 + 4)", ["2", "*", "(", "3", "+", "4", ")"])


def test_numbers_with_several_digits():
    check("12 + 345", ["12", "+", "345"])


def test_numbers_with_a_point():
    check("3.5 - 0.25", ["3.5", "-", "0.25"])


def test_without_spaces():
    check("2*(30-x)", ["2", "*", "(", "30", "-", "x", ")"])


def test_names():
    check("price * two", ["price", "*", "two"])
    check("3x", ["3", "x"])


def test_many_spaces():
    check("  1   +  2 ", ["1", "+", "2"])


def test_an_empty_text():
    check("", [])
