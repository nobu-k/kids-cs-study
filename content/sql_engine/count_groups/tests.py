def check(table: Table, name: str, expected: Table) -> None:
    check_equal(f"count_groups({table}, {name!r})", count_groups(table, name), expected)


def test_books_per_author():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "author_id",
        Table(["author_id", "count"], [[1, 2], [3, 2]]),
    )


def test_every_row_is_a_group():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "year",
        Table(["year", "count"], [[1815, 1], [1817, 1], [1906, 1], [1914, 1]]),
    )


def test_groups_of_texts():
    check(
        Table(["genre"], [["poem"], ["novel"], ["poem"]]),
        "genre",
        Table(["genre", "count"], [["novel", 1], ["poem", 2]]),
    )


def test_no_rows():
    check(Table(["genre"], []), "genre", Table(["genre", "count"], []))
