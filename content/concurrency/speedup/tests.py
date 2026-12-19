def test_a_picture():
    width, height = 60, 20
    rows = [["."] * width for _ in range(height)]
    for color, percent in (("g", 5), ("b", 10), ("r", 25)):
        for column in range(width):
            value = round(speedup(percent, 100 - percent, 2 * column + 1) or 0)
            if 0 <= value < height:
                rows[height - 1 - value][column] = color
    show_picture("More workers, but soon there is not much more speed", rows)
    check_close("speedup(5, 95, 1)", speedup(5, 95, 1), 1)


def test_the_example():
    check_close("speedup(2, 18, 2)", speedup(2, 18, 2), 20 / 11)
    check_close("speedup(2, 18, 18)", speedup(2, 18, 18), 20 / 3)


def test_everything_can_be_shared():
    check_close("speedup(0, 10, 8)", speedup(0, 10, 8), 8)


def test_nothing_can_be_shared():
    check_close("speedup(10, 0, 8)", speedup(10, 0, 8), 1)
