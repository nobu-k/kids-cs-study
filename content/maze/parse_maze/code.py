def parse_maze(text: str) -> Maze:
    """Returns the rows of the map, each of them as a list of characters."""
    #: begin
    return [list(line) for line in text.splitlines()]
    #: end
