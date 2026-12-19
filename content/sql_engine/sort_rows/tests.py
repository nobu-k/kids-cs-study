def check(table: Table, name: str, descending: bool, expected: Table) -> None:
    what = f"sort_rows({table}, {name!r}, {descending})"
    check_equal(what, sort_rows(table, name, descending), expected)


def test_by_the_year():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "year",
        False,
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Persuasion", 1, 1817], ["Botchan", 3, 1906], ["Kokoro", 3, 1914]],
        ),
    )


def test_the_newest_first():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "year",
        True,
        Table(
            ["title", "author_id", "year"],
            [["Kokoro", 3, 1914], ["Botchan", 3, 1906], ["Persuasion", 1, 1817], ["Emma", 1, 1815]],
        ),
    )


def test_by_a_text():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "title",
        False,
        Table(
            ["title", "author_id", "year"],
            [["Botchan", 3, 1906], ["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817]],
        ),
    )


def test_equal_values_stay_in_order():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "author_id",
        False,
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Persuasion", 1, 1817], ["Kokoro", 3, 1914], ["Botchan", 3, 1906]],
        ),
    )
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "author_id",
        True,
        Table(
            ["title", "author_id", "year"],
            [["Kokoro", 3, 1914], ["Botchan", 3, 1906], ["Emma", 1, 1815], ["Persuasion", 1, 1817]],
        ),
    )
