def check(board: str, expected: list[str]) -> None:
    check_equal(f'next_boards("{board}")', next_boards(board), expected)


def test_one_empty_cell():
    check("XOXXOOOX.", ["XOXXOOOXX"])


def test_it_is_the_turn_of_x():
    check("XOXOXO...", ["XOXOXOX..", "XOXOXO.X.", "XOXOXO..X"])


def test_it_is_the_turn_of_o():
    check("XOXOX.O.X", ["XOXOXOO.X", "XOXOX.OOX"])


def test_the_first_move():
    boards = next_boards(".........")
    check_equal("the number of boards after the first move", len(boards), 9)
    check_equal("the first one", boards[0], "X........")
    check_equal("the last one", boards[8], "........X")


def test_no_empty_cell():
    check("XOXXOOOXX", [])
