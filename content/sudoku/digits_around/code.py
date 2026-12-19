def digits_around(grid: Grid, row: int, column: int) -> set[int]:
    """Returns the set of the digits in the same row, column and box as an empty cell."""
    #: begin
    top, left = row // 3 * 3, column // 3 * 3
    digits = set()
    for i in range(9):
        digits.add(grid[row][i])
        digits.add(grid[i][column])
        digits.add(grid[top + i // 3][left + i % 3])
    digits.discard(0)
    return digits
    #: end
