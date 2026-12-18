def first_empty(grid):
    """Returns the position (row, column) of the first empty cell, or None."""
    #: begin
    for row in range(9):
        for column in range(9):
            if grid[row][column] == 0:
                return row, column
    return None
    #: end
