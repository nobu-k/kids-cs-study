def check(table: Table, name: str, operator: str, value: Value, expected: Table) -> None:
    what = f"choose_rows({table}, {name!r}, {operator!r}, {value})"
    check_equal(what, choose_rows(table, name, operator, value), expected)


def test_greater():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "year",
        ">",
        1900,
        Table(["title", "author_id", "year"], [["Kokoro", 3, 1914], ["Botchan", 3, 1906]]),
    )


def test_smaller():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "year",
        "<",
        1817,
        Table(["title", "author_id", "year"], [["Emma", 1, 1815]]),
    )


def test_equal():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "title",
        "=",
        "Emma",
        Table(["title", "author_id", "year"], [["Emma", 1, 1815]]),
    )


def test_no_row_fits():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "author_id",
        "=",
        99,
        Table(["title", "author_id", "year"], []),
    )
