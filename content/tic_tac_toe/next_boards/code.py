def next_boards(board: str) -> list[str]:
    """Returns the boards after each possible move, in the order of the cells."""
    #: begin
    player = next_player(board)
    result = []
    for cell in range(9):
        if board[cell] == ".":
            result.append(board[:cell] + player + board[cell + 1 :])
    return result
    #: end
