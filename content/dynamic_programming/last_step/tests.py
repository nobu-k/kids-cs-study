def check(a: str, b: str, i: int, j: int, expected: str) -> None:
    table = edit_table(a, b)
    check_equal(f"last_step({a!r}, {b!r}, table, {i}, {j})", last_step(a, b, table, i, j), expected)


def test_insert():
    check("plan", "lane", 4, 4, "insert")


def test_keep():
    check("plan", "lane", 4, 3, "keep")


def test_delete():
    check("cart", "cat", 3, 2, "delete")


def test_replace():
    check("house", "mouse", 1, 1, "replace")


def test_first_column():
    check("plan", "lane", 1, 0, "delete")


def test_first_row():
    check("plan", "lane", 0, 2, "insert")
