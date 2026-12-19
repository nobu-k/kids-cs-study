def best_move(board: str) -> str:
    """Returns the board after the best move of the player whose turn it is."""
    #: begin
    memory = {}
    best = None
    for next_board in next_boards(board):
        value = outcome_with_memory(next_board, memory)
        if next_player(board) == "O":
            value = -value
        if best is None or value > best_value:
            best = next_board
            best_value = value
    return best
    #: end
