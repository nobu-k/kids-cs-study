def check(query: str, columns: list[str], rows: list[list[Value]]) -> None:
    database = {
        "book": Table(
            ["title", "author_id", "year"],
            [
                ["Emma", 1, 1815],
                ["Kokoro", 3, 1914],
                ["Persuasion", 1, 1817],
                ["Botchan", 3, 1906],
                ["Five Weeks in a Balloon", 2, 1863],
            ],
        ),
        "author": Table(["id", "name"], [[1, "Austen"], [2, "Verne"], [3, "Soseki"]]),
    }
    result = run(query, database)
    show_table(query, result)
    check_equal(query, result, Table(columns, rows))


def test_one_column():
    check("SELECT name FROM author", ["name"], [["Austen"], ["Verne"], ["Soseki"]])


def test_where():
    check("SELECT title, year FROM book WHERE year > 1910", ["title", "year"], [["Kokoro", 1914]])


def test_order_and_limit():
    check("SELECT title FROM book ORDER BY year LIMIT 2", ["title"], [["Emma"], ["Persuasion"]])


def test_join():
    check(
        "SELECT title FROM book JOIN author ON author_id = id WHERE name = 'Austen'",
        ["title"],
        [["Emma"], ["Persuasion"]],
    )


def test_everything_together():
    check(
        "SELECT name, count FROM book JOIN author ON author_id = id"
        " WHERE year < 1910 GROUP BY name ORDER BY count DESC LIMIT 2",
        ["name", "count"],
        [["Austen", 2], ["Soseki", 1]],
    )
