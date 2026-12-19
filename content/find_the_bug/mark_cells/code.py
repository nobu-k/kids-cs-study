def mark_cells(rows: int, columns: int, cells: list[tuple[int, int]]) -> list[list[int]]:
    """Returns a grid of zeros, with a 1 in each of the `cells` (row, column)."""
    #: bug
    grid = [[0] * columns] * rows
    for row, column in cells:
        grid[row][column] = 1
    return grid
    #: begin
    grid = [[0] * columns for _ in range(rows)]
    for row, column in cells:
        grid[row][column] = 1
    return grid
    #: end
