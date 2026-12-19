def test_a_star():
    for frame in range(24):
        canvas = new_canvas(45, 45)
        corners: list[tuple[int, int]] = []
        for i in range(5):
            # Every second corner of a pentagon makes a star.
            angle = 4 * math.pi * i / 5 + 2 * math.pi * frame / 24 / 5
            x, y = rotate(0, -20, angle) or (0, 0)
            corners.append((round(22 + x), round(22 + y)))
        for i in range(5):
            draw_line(canvas, *corners[i - 1], *corners[i], "y")
        show_picture("A turning star", canvas)
    check_close("rotate(0, -20, 0)", rotate(0, -20, 0), (0, -20))


def test_a_quarter_turn():
    check_close("rotate(1, 0, pi / 2)", rotate(1, 0, math.pi / 2), (0, 1))
    check_close("rotate(0, 1, pi / 2)", rotate(0, 1, math.pi / 2), (-1, 0))


def test_half_a_turn():
    check_close("rotate(3, 2, pi)", rotate(3, 2, math.pi), (-3, -2))


def test_there_and_back():
    x, y = rotate(3, 4, 0.7)
    check_close("rotate(..., -0.7) after rotate(3, 4, 0.7)", rotate(x, y, -0.7), (3, 4))
