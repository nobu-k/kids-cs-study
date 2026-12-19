def swapped(board: Board, a: int, b: int) -> Board:
    """Returns a board like `board`, but with the positions `a` and `b` exchanged."""
    #: begin
    cells = list(board)
    cells[a], cells[b] = cells[b], cells[a]
    return tuple(cells)
    #: end
