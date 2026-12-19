def check(text: str, expected: bool) -> None:
    check_equal(f"brackets_match({text!r})", brackets_match(text), expected)


def test_matching_brackets():
    check("()", True)
    check("([]{})", True)
    check("f(a[1], {2})", True)


def test_wrong_closing_bracket():
    check("(]", False)
    check("f(a[1)]", False)


def test_bracket_that_is_never_closed():
    check("(", False)
    check("f(a[1]", False)


def test_bracket_that_was_never_opened():
    check(")", False)
    check("f(a))", False)
    check(")(", False)


def test_text_without_brackets():
    check("", True)
    check("a + b", True)
