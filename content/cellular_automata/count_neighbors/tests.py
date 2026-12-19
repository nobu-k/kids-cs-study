def check(row: int, column: int, expected: int) -> None:
    grid = grid_of("#...", "##..", "....", ".#.#")
    check_equal(f"count_neighbors(grid, {row}, {column})", count_neighbors(grid, row, column), expected)


def test_in_the_middle():
    check(1, 1, 2)
    check(2, 1, 3)


def test_the_cell_itself_does_not_count():
    check(1, 0, 2)


def test_at_the_edges():
    check(0, 0, 4)
    check(3, 3, 1)
