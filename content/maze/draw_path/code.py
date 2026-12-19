def draw_path(maze: Maze, path: list[Position]) -> str:
    """Returns the map as text, with a dot for each cell between the ends of `path`."""
    #: begin
    rows = [list(row) for row in maze]
    for row, column in path[1:-1]:
        rows[row][column] = "."
    return "\n".join("".join(row) for row in rows)
    #: end
