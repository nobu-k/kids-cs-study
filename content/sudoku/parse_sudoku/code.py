def parse_sudoku(text: str) -> Grid:
    """Returns the rows of the puzzle as lists of numbers, with 0 for an empty cell."""
    #: begin
    grid = []
    for line in text.splitlines():
        grid.append([0 if character == "." else int(character) for character in line])
    return grid
    #: end
