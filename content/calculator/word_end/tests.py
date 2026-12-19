def check(text: str, start: int, expected: int) -> None:
    check_equal(f"word_end({text!r}, {start})", word_end(text, start), expected)


def test_a_number():
    check("12 + 345", 0, 2)
    check("12 + 345", 5, 8)


def test_a_number_with_a_point():
    check("3.25-x", 0, 4)


def test_a_name():
    check("price*12", 0, 5)


def test_a_sign():
    check("price*12", 5, 6)
    check("((1))", 0, 1)
    check("((1))", 4, 5)


def test_a_number_before_a_name():
    check("12x", 0, 2)
    check("x12", 0, 1)
