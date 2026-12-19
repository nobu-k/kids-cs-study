def explore(maze: Maze, start: Position) -> dict[Position, Position | None]:
    """Returns a dict that has each cell that can be reached from `start` as a key.

    The value is the cell before it on a shortest way from `start`. For `start`
    itself, it is None.
    """
    #: begin
    previous: dict[Position, Position | None] = {start: None}
    queue = deque([start])
    while queue:
        cell = queue.popleft()
        for neighbor in open_neighbors(maze, cell):
            if neighbor not in previous:
                previous[neighbor] = cell
                queue.append(neighbor)
    return previous
    #: end
