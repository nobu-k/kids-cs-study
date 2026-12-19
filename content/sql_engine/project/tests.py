def check(table: Table, names: list[str], expected: Table) -> None:
    check_equal(f"project({table}, {names})", project(table, names), expected)


def test_one_column():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        ["title"],
        Table(["title"], [["Emma"], ["Kokoro"], ["Persuasion"], ["Botchan"]]),
    )


def test_another_order():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        ["year", "title"],
        Table(
            ["year", "title"],
            [[1815, "Emma"], [1914, "Kokoro"], [1817, "Persuasion"], [1906, "Botchan"]],
        ),
    )


def test_no_rows():
    check(Table(["a", "b"], []), ["b"], Table(["b"], []))
