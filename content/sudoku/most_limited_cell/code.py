def most_limited_cell(grid: Grid) -> tuple[int, int] | None:
    """Returns the position (row, column) of the empty cell with the fewest candidates.

    Returns None if there is no empty cell.
    """
    #: begin
    best = None
    fewest = 10
    for row in range(9):
        for column in range(9):
            if grid[row][column] == 0:
                count = len(candidates(grid, row, column))
                if count < fewest:
                    best = row, column
                    fewest = count
    return best
    #: end
