def test_the_size():
    grid = parse_sudoku(SAMPLE)
    check_equal("the lengths of the rows", [len(row) for row in grid], [9] * 9)


def test_digits():
    grid = parse_sudoku(SAMPLE)
    check_equal("grid[0][0]", grid[0][0], 5)
    check_equal("grid[1][3]", grid[1][3], 1)
    check_equal("grid[8][7]", grid[8][7], 7)


def test_empty_cells():
    grid = parse_sudoku(SAMPLE)
    check_equal("grid[0][2]", grid[0][2], 0)
    check_equal("grid[8][0]", grid[8][0], 0)


def test_the_whole_puzzle():
    check_equal("parse_sudoku(sample)", parse_sudoku(SAMPLE), grid_of(SAMPLE))
