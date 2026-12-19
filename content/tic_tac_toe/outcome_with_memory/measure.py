def board_with(empty: int) -> str:
    """Returns a board with the given number of empty cells, on which nobody has won yet."""
    board = list("." * 9)
    for number, cell in enumerate([0, 1, 2, 4, 3, 5, 7, 6, 8][: 9 - empty]):
        board[cell] = "XO"[number % 2]
    return "".join(board)


def with_memory(empty: int) -> float:
    board = board_with(empty)
    return time_of(lambda: outcome_with_memory(board, {}))


def without_memory(empty: int) -> float:
    board = board_with(empty)
    return time_of(lambda: outcome(board))


def measure_all() -> None:
    cases = {"with memory": with_memory, "without memory": without_memory}
    print("@bounded")
    measure("The outcome of a board with n empty cells", "n", [2, 3, 4, 5, 6, 7], cases)
