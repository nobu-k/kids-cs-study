def outcome_with_memory(board: str, memory: dict[str, int]) -> int:
    """Returns 1 if X wins, -1 if O wins, and 0 for a draw, if nobody makes mistakes.

    `memory` is a dict with the outcomes that are known already.
    """
    #: bug
    # TODO: use the memory. Everything else is right already.
    if winner(board) == "X":
        result = 1
    elif winner(board) == "O":
        result = -1
    elif "." not in board:
        result = 0
    else:
        outcomes = [outcome_with_memory(next_board, memory) for next_board in next_boards(board)]
        result = max(outcomes) if next_player(board) == "X" else min(outcomes)
    return result
    #: begin
    if board in memory:
        return memory[board]
    if winner(board) == "X":
        result = 1
    elif winner(board) == "O":
        result = -1
    elif "." not in board:
        result = 0
    else:
        outcomes = [outcome_with_memory(next_board, memory) for next_board in next_boards(board)]
        result = max(outcomes) if next_player(board) == "X" else min(outcomes)
    memory[board] = result
    return result
    #: end
