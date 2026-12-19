def check(row: int, column: int, expected: list[int]) -> None:
    result = candidates(grid_of(SAMPLE), row, column)
    check_equal(f"candidates(sample, {row}, {column})", result, expected)


def test_several_candidates():
    check(0, 2, [1, 2, 4])
    check(8, 0, [1, 2, 3])


def test_only_one_candidate():
    check(4, 4, [5])


def test_no_candidates():
    grid = [[0] * 9 for _ in range(9)]
    grid[0] = [1, 2, 3, 4, 5, 6, 7, 8, 0]
    grid[4][8] = 9
    check_equal("the candidates for the last cell of the row", candidates(grid, 0, 8), [])


def test_an_empty_grid():
    grid = [[0] * 9 for _ in range(9)]
    check_equal("candidates(empty, 3, 3)", candidates(grid, 3, 3), [1, 2, 3, 4, 5, 6, 7, 8, 9])
