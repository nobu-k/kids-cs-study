def check(pattern: str, text: str, expected: bool) -> None:
    check_equal(f"matches_simple({pattern!r}, {text!r})", matches_simple(pattern, text), expected)


def test_letters():
    check("cat", "cat", True)
    check("cat", "cut", False)


def test_dots():
    check("c.t", "cut", True)
    check("...", "dog", True)
    check(".at", "cut", False)


def test_different_lengths():
    check("cat", "cats", False)
    check("cats", "cat", False)
    check("c.t", "cart", False)


def test_empty():
    check("", "", True)
    check("", "a", False)
    check(".", "", False)
