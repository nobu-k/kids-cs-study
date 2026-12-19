def check(text: str, expected: bool) -> None:
    check_equal(f"is_palindrome({text!r})", is_palindrome(text), expected)


def test_odd_length():
    check("level", True)


def test_even_length():
    check("noon", True)


def test_different_ends():
    check("stack", False)


def test_difference_inside():
    check("abcdba", False)
    check("abca", False)


def test_one_letter():
    check("a", True)


def test_no_letters():
    check("", True)


def test_two_letters():
    check("aa", True)
    check("ab", False)
