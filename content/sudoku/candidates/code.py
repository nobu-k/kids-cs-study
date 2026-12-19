def candidates(grid: Grid, row: int, column: int) -> list[int]:
    """Returns the digits that are possible in an empty cell, in ascending order."""
    #: begin
    taken = digits_around(grid, row, column)
    return [digit for digit in range(1, 10) if digit not in taken]
    #: end
