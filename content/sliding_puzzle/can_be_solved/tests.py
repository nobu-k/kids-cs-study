def check(board: Board, expected: bool) -> None:
    check_equal(f"can_be_solved({board})", can_be_solved(board), expected)


def test_the_solved_board():
    check(GOAL, True)


def test_two_tiles_exchanged():
    check((1, 2, 3, 4, 5, 6, 8, 7, 0), False)
    check((2, 1, 3, 4, 5, 6, 7, 8, 0), False)


def test_the_gap_does_not_count():
    # These boards are one, two and three moves away from the solved one.
    check((1, 2, 3, 4, 5, 6, 7, 0, 8), True)
    check((1, 2, 3, 4, 5, 6, 0, 7, 8), True)
    check((1, 2, 3, 0, 5, 6, 4, 7, 8), True)


def test_mixed_boards():
    check((8, 1, 3, 4, 0, 2, 7, 6, 5), True)
    check((1, 8, 3, 4, 0, 2, 7, 6, 5), False)
    check((7, 2, 4, 5, 0, 6, 8, 3, 1), True)
    check((7, 2, 4, 5, 0, 6, 8, 1, 3), False)
