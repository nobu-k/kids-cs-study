def check(rows: list[list[int]], expected: list[list[int]]) -> None:
    check_equal(f"to_columns({rows})", to_columns(rows), expected)


def test_three_rows():
    check(
        [[1, 1815, 474], [2, 1914, 248], [3, 1000, 120]],
        [[1, 2, 3], [1815, 1914, 1000], [474, 248, 120]],
    )


def test_one_row():
    check([[5, 6]], [[5], [6]])


def test_one_column():
    check([[5], [6], [7]], [[5, 6, 7]])


def test_no_rows():
    check([], [])
