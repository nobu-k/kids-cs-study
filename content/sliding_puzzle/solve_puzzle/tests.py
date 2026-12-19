def show(boards: list[Board]) -> None:
    """Prints the boards next to each other, eight in a line."""
    for i in range(0, len(boards), 8):
        for row in range(3):
            rows = [board[3 * row : 3 * row + 3] for board in boards[i : i + 8]]
            print("    ".join(" ".join(map(str, cells)).replace("0", " ") for cells in rows))
        print()


def check(board: Board, moves: int) -> list[Board]:
    solution = solve_puzzle(board)
    if not solution:
        raise CheckFailed(f"solve_puzzle({board}) has not found the solution")
    check_equal("the first board", solution[0], board)
    check_equal("the last board", solution[-1], GOAL)
    for a, b in zip(solution, solution[1:]):
        if b not in next_boards(a):
            raise CheckFailed(f"there is no move from {a} to {b}")
    check_equal(f"the number of moves from {board}", len(solution) - 1, moves)
    return solution


def test_it_is_solved_already():
    check_equal("solve_puzzle(GOAL)", solve_puzzle(GOAL), [GOAL])


def test_one_move():
    check((1, 2, 3, 4, 5, 6, 7, 0, 8), 1)


def test_the_board_from_the_beginning():
    show(check((8, 1, 3, 4, 0, 2, 7, 6, 5), 14))


def test_one_of_the_hardest_boards():
    check((8, 6, 7, 2, 5, 4, 3, 0, 1), 31)


def test_there_is_no_solution():
    board = (1, 2, 3, 4, 5, 6, 8, 7, 0)
    check_equal(f"solve_puzzle({board})", solve_puzzle(board), None)
