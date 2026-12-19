def check(cells: list[tuple[int, int, int]], row: int, column: int, expected: set[int]) -> None:
    """Checks a grid that has only the given cells, written as (row, column, digit)."""
    grid = [[0] * 9 for _ in range(9)]
    for r, c, digit in cells:
        grid[r][c] = digit
    what = f"digits_around(grid, {row}, {column}) with the cells (row, column, digit) {cells}"
    check_equal(what, digits_around(grid, row, column), expected)


def test_an_empty_grid():
    check([], 4, 4, set())


def test_the_row():
    check([(4, 0, 7), (4, 8, 2)], 4, 4, {2, 7})


def test_the_column():
    check([(0, 4, 7), (8, 4, 2)], 4, 4, {2, 7})


def test_the_box():
    check([(3, 3, 7), (5, 5, 2)], 4, 4, {2, 7})
    check([(6, 6, 1), (7, 7, 2)], 8, 8, {1, 2})
    check([(2, 5, 9)], 0, 3, {9})


def test_cells_that_do_not_matter():
    check([(0, 0, 1), (2, 5, 2), (5, 6, 3), (6, 3, 4)], 4, 4, set())


def test_the_sample():
    grid = grid_of(SAMPLE)
    check_equal("digits_around(sample, 0, 2)", digits_around(grid, 0, 2), {3, 5, 6, 7, 8, 9})
    expected = {1, 2, 3, 4, 6, 7, 8, 9}
    check_equal("digits_around(sample, 4, 4)", digits_around(grid, 4, 4), expected)
