SOLUTION = [
    "417369825",
    "632158947",
    "958724316",
    "825437169",
    "791586432",
    "346912758",
    "289643571",
    "573291684",
    "164875293",
]

# The digits that are given in a hard puzzle.
GIVEN = {
    (0, 0), (0, 6), (0, 8), (1, 1), (2, 3), (3, 1), (3, 7), (4, 4), (4, 6),
    (5, 4), (6, 3), (6, 5), (6, 7), (7, 0), (7, 3), (8, 0), (8, 2),
}  # fmt: skip


def make_puzzle(empty: int) -> Grid:
    """Returns the solution without its last digits: `empty` of them are missing."""
    grid = [[int(digit) for digit in line] for line in SOLUTION]
    cells = [(row, column) for row in range(9) for column in range(9)]
    for row, column in [cell for cell in cells if cell not in GIVEN][-empty:]:
        grid[row][column] = 0
    return grid


def with_first_empty(empty: int) -> float:
    grid = make_puzzle(empty)
    return time_of(lambda: solve(grid, first_empty))


def with_most_limited_cell(empty: int) -> float:
    grid = make_puzzle(empty)
    return time_of(lambda: solve(grid, most_limited_cell))


def measure_all() -> None:
    cases = {"first_empty": with_first_empty, "most_limited_cell": with_most_limited_cell}
    print("@bounded")
    measure("Solving a puzzle with n empty cells", "n", [35, 40, 45, 50, 55], cases)
