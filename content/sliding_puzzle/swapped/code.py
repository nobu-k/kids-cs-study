def swapped(board, a, b):
    """Returns a board like `board`, but with the positions `a` and `b` exchanged."""
    #: begin
    cells = list(board)
    cells[a], cells[b] = cells[b], cells[a]
    return tuple(cells)
    #: end
