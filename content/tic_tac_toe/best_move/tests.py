def check(board: str, expected: str) -> None:
    check_equal(f'best_move("{board}")', best_move(board), expected)


def test_win():
    check("XX.OO....", "XXXOO....")


def test_prevent_a_win():
    check("XX..O....", "XXO.O....")
    check("XOX.O....", "XOX.O..X.")


def test_the_only_good_answer():
    # After a move into the corner, every answer but the center loses.
    check("X........", "X...O....")


def play(board: str, player: str, moves: dict[str, str], results: set[str | None]) -> None:
    """Plays against every possible opponent and collects the winners."""
    if winner(board) is not None or "." not in board:
        results.add(winner(board))
    elif next_player(board) == player:
        if board not in moves:
            moves[board] = best_move(board)
        play(moves[board], player, moves, results)
    else:
        for next_board in next_boards(board):
            play(next_board, player, moves, results)


def test_never_lose_as_x():
    results = set()
    play(".........", "X", {}, results)
    check_equal("the opponent has won a game", "O" in results, False)


def test_never_lose_as_o():
    results = set()
    play(".........", "O", {}, results)
    check_equal("the opponent has won a game", "X" in results, False)


def test_a_game_against_itself():
    boards = ["........."]
    while winner(boards[-1]) is None and "." in boards[-1]:
        next_board = best_move(boards[-1])
        if next_board not in next_boards(boards[-1]):
            raise CheckFailed(f"{next_board} is not a board after {boards[-1]}")
        boards.append(next_board)
    for row in range(3):
        print("   ".join(" ".join(board[3 * row : 3 * row + 3]) for board in boards))
    check_equal("the winner", winner(boards[-1]), None)
