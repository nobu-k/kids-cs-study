def check(a: str, b: str, expected: int) -> None:
    check_equal(f"distance({a!r}, {b!r})", distance(a, b), expected)


def test_the_example():
    check("plan", "lane", 2)


def test_equal_words():
    check("tree", "tree", 0)


def test_one_change():
    check("hose", "house", 1)
    check("house", "hose", 1)
    check("mouse", "house", 1)


def test_several_changes():
    check("kitten", "sitting", 3)
    check("recieve", "receive", 2)


def test_empty_words():
    check("", "abc", 3)
    check("abc", "", 3)
    check("", "", 0)
