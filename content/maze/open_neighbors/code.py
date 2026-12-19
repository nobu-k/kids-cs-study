def open_neighbors(maze: Maze, position: Position) -> list[Position]:
    """Returns the positions next to `position` that are on the map and not a wall."""
    #: begin
    row, column = position
    result = []
    for r, c in [(row - 1, column), (row + 1, column), (row, column - 1), (row, column + 1)]:
        if 0 <= r < len(maze) and 0 <= c < len(maze[r]) and maze[r][c] != "#":
            result.append((r, c))
    return result
    #: end
