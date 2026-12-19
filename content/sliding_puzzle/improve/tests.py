A = (1, 2, 3, 4, 5, 6, 7, 0, 8)
B = (1, 2, 3, 4, 5, 0, 7, 8, 6)


def check(
    moves: dict[Board, int],
    previous: dict[Board, Board | None],
    expected: bool,
    expected_moves: int,
    expected_previous: Board,
) -> None:
    what = f"improve(GOAL, A, moves, previous) with {moves[A]} moves to A and {moves.get(GOAL)} to GOAL"
    check_equal(what, improve(GOAL, A, moves, previous), expected)
    check_equal(f"{what}. The moves to GOAL", moves[GOAL], expected_moves)
    check_equal(f"{what}. The board before GOAL", previous[GOAL], expected_previous)


def test_a_new_board():
    check({A: 2}, {A: None}, True, 3, A)


def test_a_shorter_way():
    check({A: 2, B: 8, GOAL: 9}, {A: None, B: None, GOAL: B}, True, 3, A)


def test_a_longer_way():
    check({A: 6, B: 2, GOAL: 3}, {A: None, B: None, GOAL: B}, False, 3, B)


def test_the_same_number_of_moves():
    check({A: 2, B: 2, GOAL: 3}, {A: None, B: None, GOAL: B}, False, 3, B)
