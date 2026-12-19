# Functions used by the tests.
def picture_of(grid: list[list[int]]) -> list[list[str]]:
    """The living cells of a grid in color."""
    return [["g" if cell == 1 else "." for cell in row] for row in grid]


def grid_of(*rows: str) -> list[list[int]]:
    """Creates a grid from texts. A # is a living cell."""
    return [[int(cell == "#") for cell in row] for row in rows]
