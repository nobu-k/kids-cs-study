def check(start: Board, moves: int) -> int:
    """Counts the moves from GOAL back to the start."""
    previous = explore(start)
    board, count = GOAL, 0
    while previous[board] is not None:
        board = previous[board]
        count += 1
        if count > len(previous):
            raise CheckFailed("the way back never arrives at the start")
    check_equal("the first board", board, start)
    check_equal(f"the number of moves from {start}", count, moves)
    return len(previous)


def test_the_solved_board():
    check_equal("the board before GOAL", explore(GOAL)[GOAL], None)


def test_a_few_moves():
    check((1, 2, 3, 4, 5, 6, 7, 0, 8), 1)
    check((1, 2, 3, 0, 4, 6, 7, 5, 8), 3)


def test_fourteen_moves():
    check((8, 1, 3, 4, 0, 2, 7, 6, 5), 14)


def test_twenty_moves_without_looking_at_many_boards():
    found = check((7, 2, 4, 5, 0, 6, 8, 3, 1), 20)
    if found > 5000:
        raise CheckFailed(f"the search has found {found} boards; does it use the estimate?")


def test_one_of_the_hardest_boards():
    check((8, 6, 7, 2, 5, 4, 3, 0, 1), 31)
