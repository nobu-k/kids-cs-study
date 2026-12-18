def winner(board):
    """Returns the player who has three in a line, "X" or "O", or None."""
    #: begin
    for a, b, c in LINES:
        if board[a] != "." and board[a] == board[b] == board[c]:
            return board[a]
    return None
    #: end
