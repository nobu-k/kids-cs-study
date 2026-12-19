def check(board: Board, expected: list[Board]) -> None:
    # The order does not matter, so the test sorts the boards.
    what = f"next_boards({board}), sorted by the test"
    check_equal(what, sorted(next_boards(board)), sorted(expected))


def test_the_gap_is_in_the_middle():
    check(
        (8, 1, 3, 4, 0, 2, 7, 6, 5),
        [
            (8, 0, 3, 4, 1, 2, 7, 6, 5),
            (8, 1, 3, 4, 6, 2, 7, 0, 5),
            (8, 1, 3, 0, 4, 2, 7, 6, 5),
            (8, 1, 3, 4, 2, 0, 7, 6, 5),
        ],
    )


def test_the_gap_is_in_a_corner():
    check(GOAL, [(1, 2, 3, 4, 5, 0, 7, 8, 6), (1, 2, 3, 4, 5, 6, 7, 0, 8)])
    check((0, 1, 2, 3, 4, 5, 6, 7, 8), [(3, 1, 2, 0, 4, 5, 6, 7, 8), (1, 0, 2, 3, 4, 5, 6, 7, 8)])


def test_the_gap_is_at_the_left_side():
    check(
        (1, 2, 3, 0, 4, 5, 6, 7, 8),
        [
            (0, 2, 3, 1, 4, 5, 6, 7, 8),
            (1, 2, 3, 6, 4, 5, 0, 7, 8),
            (1, 2, 3, 4, 0, 5, 6, 7, 8),
        ],
    )


def test_the_gap_is_at_the_right_side():
    check(
        (1, 2, 3, 4, 5, 0, 7, 8, 6),
        [
            (1, 2, 0, 4, 5, 3, 7, 8, 6),
            (1, 2, 3, 4, 5, 6, 7, 8, 0),
            (1, 2, 3, 4, 0, 5, 7, 8, 6),
        ],
    )
