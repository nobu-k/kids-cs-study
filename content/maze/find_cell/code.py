def find_cell(maze: Maze, wanted: str) -> Position | None:
    """Returns the position (row, column) of the character `wanted`, or None."""
    #: begin
    for row in range(len(maze)):
        for column in range(len(maze[row])):
            if maze[row][column] == wanted:
                return row, column
    return None
    #: end
