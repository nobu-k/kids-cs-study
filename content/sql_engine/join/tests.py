def check(left: Table, right: Table, left_name: str, right_name: str, expected: Table) -> None:
    what = f"join({left}, {right}, {left_name!r}, {right_name!r})"
    check_equal(what, join(left, right, left_name, right_name), expected)


def test_books_and_authors():
    check(
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        Table(["id", "name"], [[1, "Austen"], [2, "Verne"], [3, "Soseki"]]),
        "author_id",
        "id",
        Table(
            ["title", "author_id", "year", "id", "name"],
            [
                ["Emma", 1, 1815, 1, "Austen"],
                ["Kokoro", 3, 1914, 3, "Soseki"],
                ["Persuasion", 1, 1817, 1, "Austen"],
                ["Botchan", 3, 1906, 3, "Soseki"],
            ],
        ),
    )


def test_authors_first():
    check(
        Table(["id", "name"], [[1, "Austen"], [2, "Verne"], [3, "Soseki"]]),
        Table(
            ["title", "author_id", "year"],
            [["Emma", 1, 1815], ["Kokoro", 3, 1914], ["Persuasion", 1, 1817], ["Botchan", 3, 1906]],
        ),
        "id",
        "author_id",
        Table(
            ["id", "name", "title", "author_id", "year"],
            [
                [1, "Austen", "Emma", 1, 1815],
                [1, "Austen", "Persuasion", 1, 1817],
                [3, "Soseki", "Kokoro", 3, 1914],
                [3, "Soseki", "Botchan", 3, 1906],
            ],
        ),
    )


def test_no_partner():
    check(Table(["a"], [[1]]), Table(["b"], [[2]]), "a", "b", Table(["a", "b"], []))
