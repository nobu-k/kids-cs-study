def next_boards(board: Board) -> list[Board]:
    """Returns the boards that can be reached from `board` with one move."""
    gap = board.index(0)
    row, column = gap // 3, gap % 3
    #: begin
    result = []
    if row > 0:
        result.append(swapped(board, gap, gap - 3))
    if row < 2:
        result.append(swapped(board, gap, gap + 3))
    if column > 0:
        result.append(swapped(board, gap, gap - 1))
    if column < 2:
        result.append(swapped(board, gap, gap + 1))
    return result
    #: end
