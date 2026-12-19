def check(board: str, expected: int) -> None:
    check_equal(f'outcome("{board}")', outcome(board), expected)


def test_the_game_is_over():
    check("XXXOO....", 1)
    check("XX.OOOX..", -1)
    check("XOXXOOOXX", 0)


def test_x_wins_with_the_next_move():
    check("XX.OO....", 1)


def test_o_wins_with_the_next_move():
    check("XX.OO.X..", -1)


def test_o_can_prevent_it():
    check("XX..O....", 0)


def test_a_trap():
    # X can attack in two places at once. O can stop only one of them.
    check("X.X.O.O..", 1)
    check("X.O.O.X..", 1)
    check("XO.......", 1)


def test_nobody_wins_without_a_mistake():
    check("X...O....", 0)
