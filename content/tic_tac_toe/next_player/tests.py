def check(board: str, expected: str) -> None:
    check_equal(f'next_player("{board}")', next_player(board), expected)


def test_x_begins():
    check(".........", "X")


def test_o_is_next():
    check("X........", "O")
    check("....X....", "O")


def test_they_take_turns():
    check("X...O....", "X")
    check("X..XO....", "O")
    check("XO.XO...X", "O")
    check("XOXOXO...", "X")
