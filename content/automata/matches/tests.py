def check(pattern: str, text: str, expected: bool) -> None:
    check_equal(f"matches({pattern!r}, {text!r})", matches(pattern, text), expected)


def test_without_a_star():
    check("c.t", "cut", True)
    check("c.t", "cart", False)


def test_how_often():
    check("go*al", "gal", True)
    check("go*al", "goal", True)
    check("go*al", "gooooal", True)
    check("go*al", "geal", False)


def test_everything():
    check(".*", "anything", True)
    check(".*", "", True)


def test_the_star_must_not_stop_too_early():
    check("a.*b", "abcb", True)
    check("a*a", "aaa", True)
    check("a*a", "", False)


def test_several_stars():
    check("a*b*c*", "aabbc", True)
    check("a*b*c*", "aabcb", False)
    check(".*a.*", "banana", True)
    check(".*a.*", "lemon", False)
