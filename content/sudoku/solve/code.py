from collections.abc import Callable


def solve(grid: Grid, choose_cell: Callable[[Grid], tuple[int, int] | None]) -> bool:
    """Fills the empty cells of `grid` and returns True.

    `choose_cell` is a function that returns an empty cell of a grid, or None.
    Returns False if there is no solution. Then the grid has not changed.
    """
    #: begin
    cell = choose_cell(grid)
    if cell is None:
        return True
    row, column = cell
    for digit in candidates(grid, row, column):
        grid[row][column] = digit
        if solve(grid, choose_cell):
            return True
    grid[row][column] = 0
    return False
    #: end
