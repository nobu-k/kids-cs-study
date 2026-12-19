def check(text: str, size: int, expected: list[tuple[int, str]]) -> None:
    check_equal(f"split_message({text!r}, {size})", split_message(text, size), expected)


def test_the_example():
    check("Hello, world!", 5, [(0, "Hello"), (1, ", wor"), (2, "ld!")])


def test_it_fits_exactly():
    check("abcdef", 3, [(0, "abc"), (1, "def")])


def test_a_short_message():
    check("Hi", 100, [(0, "Hi")])
    check("", 100, [])
