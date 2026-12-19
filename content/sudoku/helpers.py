# The puzzle from the description of parse_sudoku.
SAMPLE = """\
53..7....
6..195...
.98....6.
8...6...3
4..8.3..1
7...2...6
.6....28.
...419..5
....8..79"""

SAMPLE_SOLUTION = """\
534678912
672195348
198342567
859761423
426853791
713924856
961537284
287419635
345286179"""


def grid_of(text: str) -> Grid:
    """Creates a grid for the tests."""
    return [[int(c) for c in line.replace(".", "0")] for line in text.split("\n")]
