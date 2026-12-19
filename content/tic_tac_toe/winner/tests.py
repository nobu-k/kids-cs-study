def check(board: str, expected: str | None) -> None:
    check_equal(f'winner("{board}")', winner(board), expected)


def test_a_row():
    check("XXXOO....", "X")
    check("XX.OOOX..", "O")


def test_a_column():
    check("OX.OX..X.", "X")
    check("X.OX.O.XO", "O")


def test_a_diagonal():
    check("XO.OX...X", "X")
    check("XXO.O.OX.", "O")


def test_nobody_has_won():
    check(".........", None)
    check("XX.OO....", None)
    check("XOXXOOOXX", None)
