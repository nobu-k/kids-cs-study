def test_use_the_memory():
    # The stored number is wrong on purpose. That shows whether it is used.
    board = "XX.OO...."
    result = outcome_with_memory(board, {board: -1})
    check_equal(f'outcome_with_memory("{board}", memory), with -1 in the memory', result, -1)


def test_pass_the_memory_on():
    # Here, the wrong numbers are stored for all boards after the next move.
    memory = {"XOXXOOOXX": -1}
    result = outcome_with_memory("XOXXOOOX.", memory)
    check_equal('outcome_with_memory("XOXXOOOX.", memory)', result, -1)


def test_several_boards():
    boards = [("XXXOO....", 1), ("XX.OO.X..", -1), ("XX..O....", 0), ("X.X.O.O..", 1)]
    for board, expected in boards:
        what = f'outcome_with_memory("{board}", {{}})'
        check_equal(what, outcome_with_memory(board, {}), expected)


def test_the_empty_board():
    memory = {}
    result = outcome_with_memory(".........", memory)
    check_equal('outcome_with_memory(".........", memory)', result, 0)
    check_equal("the stored outcome of the empty board", memory.get("........."), 0)
    check_equal('the stored outcome of "XO......."', memory.get("XO......."), 1)
