def count_neighbors(grid, row, column):
    """Returns the number of living cells around this one."""
    #: begin
    count = 0
    for i in (row - 1, row, row + 1):
        for j in (column - 1, column, column + 1):
            if (i, j) != (row, column):
                count += grid[i % len(grid)][j % len(grid[0])]
    return count
    #: end
