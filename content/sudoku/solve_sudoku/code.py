def solve_sudoku(text: str) -> str | None:
    """Returns the solution of the puzzle as text, or None if there is none."""
    #: begin
    grid = parse_sudoku(text)
    if not solve(grid, most_limited_cell):
        return None
    return "\n".join("".join(str(digit) for digit in row) for row in grid)
    #: end
