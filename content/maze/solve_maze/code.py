def solve_maze(text: str) -> str | None:
    """Returns the map with a shortest way from S to G drawn into it, or None."""
    #: begin
    maze = parse_maze(text)
    previous = explore(maze, find_cell(maze, "S"))
    path = walk_back(previous, find_cell(maze, "G"))
    if path is None:
        return None
    return draw_path(maze, path)
    #: end
