def test_a_solved_puzzle():
    grid = grid_of(SAMPLE_SOLUTION)
    check_equal("solve(grid, first_empty)", solve(grid, first_empty), True)
    check_equal("the grid", grid, grid_of(SAMPLE_SOLUTION))


def test_one_empty_cell():
    grid = grid_of(SAMPLE_SOLUTION)
    grid[4][4] = 0
    check_equal("solve(grid, first_empty)", solve(grid, first_empty), True)
    check_equal("grid[4][4]", grid[4][4], 5)


def test_the_sample():
    grid = grid_of(SAMPLE)
    check_equal("solve(grid, first_empty)", solve(grid, first_empty), True)
    check_equal("the grid", grid, grid_of(SAMPLE_SOLUTION))


def test_there_is_no_solution():
    # The 1 in the first row breaks no rule, but no solution has it there.
    grid = grid_of(SAMPLE)
    grid[0][2] = 1
    before = [list(row) for row in grid]
    check_equal("solve(grid, first_empty)", solve(grid, first_empty), False)
    check_equal("the grid afterwards", grid, before)


def test_it_uses_choose_cell():
    def last_empty(grid: Grid) -> tuple[int, int] | None:
        cells = [(r, c) for r in range(9) for c in range(9) if grid[r][c] == 0]
        chosen.append(cells[-1] if cells else None)
        return chosen[-1]

    chosen = []
    grid = grid_of(SAMPLE_SOLUTION)
    grid[0][0] = grid[8][8] = 0
    check_equal("solve(grid, last_empty)", solve(grid, last_empty), True)
    check_equal("the cells chosen by last_empty", chosen, [(8, 8), (0, 0), None])
