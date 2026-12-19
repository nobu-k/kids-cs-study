def check(rows: int, columns: int, cells: list[tuple[int, int]], expected: list[list[int]]) -> None:
    what = f"mark_cells({rows}, {columns}, {cells})"
    check_equal(what, mark_cells(rows, columns, cells), expected)


def test_no_cells():
    check(2, 3, [], [[0, 0, 0], [0, 0, 0]])


def test_one_cell():
    check(3, 4, [(0, 1)], [[0, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])


def test_two_cells():
    check(2, 2, [(0, 0), (1, 1)], [[1, 0], [0, 1]])


def test_the_same_row():
    check(2, 3, [(1, 0), (1, 2)], [[0, 0, 0], [1, 0, 1]])
