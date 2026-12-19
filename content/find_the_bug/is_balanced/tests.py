def check(text: str, expected: bool) -> None:
    check_equal(f"is_balanced({text!r})", is_balanced(text), expected)


def test_balanced_texts():
    for text in ["", "(a + b)", "[(a), {b}]"]:
        check(text, True)


def test_the_wrong_partner():
    check("(]", False)
    check("([)]", False)


def test_a_closing_bracket_without_partner():
    check(")", False)
    check("())", False)


def test_an_opening_bracket_without_partner():
    check("(", False)
    check("((a)", False)
