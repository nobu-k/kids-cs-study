#: baseline new_canvas(width, height)
import math

# A canvas is a list of rows, and each row is a list of cells. A dot is an empty cell.
# The letters r, g, b, y, o, p, c and m are colors, and the digits 0 to 9 are shades
# of gray from black to white.
#
# The cell in column x and row y is canvas[y][x]. The first row is at the top.
type Canvas = list[list[str]]


def new_canvas(width: int, height: int) -> Canvas:
    return [["."] * width for _ in range(height)]


#: sections
