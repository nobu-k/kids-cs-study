def check(token: str, expected: Value) -> None:
    check_equal(f"read_value({token!r})", read_value(token), expected)


def test_a_number():
    check("1815", 1815)


def test_a_text():
    check("'Emma'", "Emma")
    check("'science fiction'", "science fiction")


def test_digits_in_quotation_marks():
    check("'1815'", "1815")


def test_an_empty_text():
    check("''", "")
