def improve(neighbor, board, moves, previous):
    """Stores the way to `neighbor` over `board` if it is the first or a shorter one.

    Returns whether it was stored.
    """
    #: begin
    count = moves[board] + 1
    if neighbor in moves and moves[neighbor] <= count:
        return False
    moves[neighbor] = count
    previous[neighbor] = board
    return True
    #: end
