def check(query: str, expected: list[str]) -> None:
    check_equal(f"tokens({query!r})", tokens(query), expected)


def test_a_simple_query():
    check("SELECT title FROM book", ["SELECT", "title", "FROM", "book"])


def test_commas_and_numbers():
    check(
        "SELECT title, year FROM book LIMIT 10",
        ["SELECT", "title", ",", "year", "FROM", "book", "LIMIT", "10"],
    )


def test_no_spaces_around_a_sign():
    check("WHERE year>1900", ["WHERE", "year", ">", "1900"])


def test_a_text_with_spaces():
    check(
        "WHERE genre = 'science fiction' LIMIT 3",
        ["WHERE", "genre", "=", "'science fiction'", "LIMIT", "3"],
    )


def test_an_empty_query():
    check("  ", [])
