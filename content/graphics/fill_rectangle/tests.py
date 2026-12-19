def test_a_house():
    canvas = new_canvas(32, 22)
    for step in range(8):
        fill_rectangle(canvas, 15 - 2 * step, 2 + step, 2 + 4 * step, 1, "r")
    fill_rectangle(canvas, 3, 10, 26, 10, "y")
    fill_rectangle(canvas, 13, 13, 5, 7, "o")
    for left in (6, 21):
        fill_rectangle(canvas, left, 12, 4, 4, "c")
    fill_rectangle(canvas, 0, 20, 32, 2, "g")
    show_picture("A house made of rectangles", canvas)
    check_equal("a row of the house", "".join(canvas[13]), "...yyyccccyyyoooooyyyccccyyyy...")


def test_the_example():
    canvas = new_canvas(5, 4)
    fill_rectangle(canvas, 1, 1, 3, 2, "r")
    check_equal("fill_rectangle(canvas, 1, 1, 3, 2, 'r')", rows_of(canvas), [".....", ".rrr.", ".rrr.", "....."])


def test_a_single_cell():
    canvas = new_canvas(3, 2)
    fill_rectangle(canvas, 2, 1, 1, 1, "b")
    check_equal("fill_rectangle(canvas, 2, 1, 1, 1, 'b')", rows_of(canvas), ["...", "..b"])
