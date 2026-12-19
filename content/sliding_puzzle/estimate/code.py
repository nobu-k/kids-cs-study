def estimate(board: Board) -> int:
    """Returns a number that is not greater than the number of moves to GOAL.

    It is the sum of the distances of the tiles from their places.
    """
    #: begin
    total = 0
    for position in range(9):
        if board[position] != 0:
            goal = board[position] - 1
            total += abs(position // 3 - goal // 3) + abs(position % 3 - goal % 3)
    return total
    #: end
