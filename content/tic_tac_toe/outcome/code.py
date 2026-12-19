def outcome(board: str) -> int:
    """Returns 1 if X wins, -1 if O wins, and 0 for a draw, if nobody makes mistakes."""
    #: begin
    if winner(board) == "X":
        return 1
    if winner(board) == "O":
        return -1
    if "." not in board:
        return 0
    outcomes = [outcome(next_board) for next_board in next_boards(board)]
    return max(outcomes) if next_player(board) == "X" else min(outcomes)
    #: end
