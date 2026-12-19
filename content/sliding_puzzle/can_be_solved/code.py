def can_be_solved(board: Board) -> bool:
    """Returns True if there are moves that lead from `board` to GOAL."""
    #: begin
    inversions = 0
    for i in range(9):
        for j in range(i):
            if board[i] != 0 and board[j] > board[i]:
                inversions += 1
    return inversions % 2 == 0
    #: end
