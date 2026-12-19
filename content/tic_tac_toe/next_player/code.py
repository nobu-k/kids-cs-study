def next_player(board: str) -> str:
    """Returns the player whose turn it is, "X" or "O"."""
    #: begin
    return "X" if board.count("X") == board.count("O") else "O"
    #: end
