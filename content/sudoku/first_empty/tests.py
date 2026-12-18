def test_the_sample():
    check_equal("first_empty(sample)", first_empty(grid_of(SAMPLE)), (0, 2))


def test_an_empty_grid():
    check_equal("first_empty(empty)", first_empty([[0] * 9 for _ in range(9)]), (0, 0))


def test_no_empty_cell():
    check_equal("first_empty(solved)", first_empty(grid_of(SAMPLE_SOLUTION)), None)


def test_the_last_cells():
    grid = grid_of(SAMPLE_SOLUTION)
    grid[8][8] = 0
    check_equal("first_empty(grid)", first_empty(grid), (8, 8))
    grid[7][8] = 0
    check_equal("first_empty(grid)", first_empty(grid), (7, 8))
