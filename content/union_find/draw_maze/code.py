def draw_maze(width: int, height: int, opened: list[tuple[int, int]]) -> list[str]:
    """Returns the lines of the maze in which the given walls are opened."""
    #: begin
    rows = [["#"] * (2 * width + 1) for _ in range(2 * height + 1)]
    for y in range(height):
        for x in range(width):
            rows[2 * y + 1][2 * x + 1] = " "
    for a, b in opened:
        rows[a // width + b // width + 1][a % width + b % width + 1] = " "
    rows[1][1] = "S"
    rows[2 * height - 1][2 * width - 1] = "G"
    return ["".join(row) for row in rows]
    #: end
