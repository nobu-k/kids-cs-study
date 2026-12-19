def walk_back(
    previous: dict[Position, Position | None], goal: Position
) -> list[Position] | None:
    """Returns the cells on the way from the start to `goal`.

    `previous` has the cell before each cell, and None for the start. Returns None
    if `goal` has not been found.
    """
    #: begin
    if goal not in previous:
        return None
    path = []
    cell = goal
    while cell is not None:
        path.append(cell)
        cell = previous[cell]
    path.reverse()
    return path
    #: end
