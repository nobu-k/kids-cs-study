def test_neighboring_positions():
    check_equal("swapped(GOAL, 7, 8)", swapped(GOAL, 7, 8), (1, 2, 3, 4, 5, 6, 7, 0, 8))


def test_distant_positions():
    check_equal("swapped(GOAL, 0, 8)", swapped(GOAL, 0, 8), (0, 2, 3, 4, 5, 6, 7, 8, 1))


def test_twice_is_the_same_board():
    board = swapped(swapped(GOAL, 2, 5), 2, 5)
    check_equal("the board after exchanging twice", board, GOAL)


def test_the_result_can_be_a_key():
    steps = {swapped(GOAL, 7, 8): 1}
    check_equal("the value for the board", steps[1, 2, 3, 4, 5, 6, 7, 0, 8], 1)
