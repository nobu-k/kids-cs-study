def check(pattern: str, name: str, expected: bool) -> None:
    check_equal(f"fits({pattern!r}, {name!r})", fits(pattern, name), expected)


def test_all_text_files():
    check("*.txt", "notes.txt", True)
    check("*.txt", "photo.png", False)


def test_a_star_at_the_end():
    check("photo*", "photo.png", True)
    check("photo*", "my photo.png", False)


def test_a_star_in_the_middle():
    check("a*z", "abcz", True)
    check("a*z", "az", True)
    check("a*z", "a", False)


def test_no_overlap():
    check("aba*aba", "ababa", False)


def test_no_star():
    check("a.txt", "a.txt", True)
    check("a.txt", "ba.txt", False)


def test_everything():
    check("*", "x", True)
