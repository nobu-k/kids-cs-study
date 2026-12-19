def check(x0: int, y0: int, x1: int, y1: int, expected: list[str]) -> None:
    canvas = new_canvas(len(expected[0]), len(expected))
    draw_line(canvas, x0, y0, x1, y1, "b")
    check_equal(f"draw_line(canvas, {x0}, {y0}, {x1}, {y1}, 'b')", rows_of(canvas), expected)


def test_many_lines():
    canvas = new_canvas(48, 48)
    for i in range(0, 48, 4):
        draw_line(canvas, 0, i, i, 47, "b")
        draw_line(canvas, 47, 47 - i, 47 - i, 0, "o")
    show_picture("Two curves that consist only of straight lines", canvas)
    check_equal("Is something drawn?", any(cell != "." for row in canvas for cell in row), True)


def test_horizontal_and_vertical():
    check(1, 1, 3, 1, [".....", ".bbb."])
    check(2, 0, 2, 2, ["..b", "..b", "..b"])


def test_diagonal():
    check(0, 0, 2, 2, ["b..", ".b.", "..b"])
    check(2, 0, 0, 2, ["..b", ".b.", "b.."])


def test_flat_and_steep():
    check(0, 0, 6, 2, ["bb.....", "..bbb..", ".....bb"])
    check(0, 0, 1, 3, ["b.", "b.", ".b", ".b"])


def test_a_single_point():
    check(1, 0, 1, 0, [".b."])
