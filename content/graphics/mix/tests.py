def test_four_corners():
    size = 48
    canvas = new_canvas(size, size)
    for y in range(size):
        for x in range(size):
            above = mix(0, 9, x / (size - 1)) or 0
            below = mix(9, 4, x / (size - 1)) or 0
            canvas[y][x] = str(min(max(round(mix(above, below, y / (size - 1)) or 0), 0), 9))
    show_picture("Only the four corners are given", canvas)
    check_equal("the corners", [canvas[0][0], canvas[0][-1], canvas[-1][0], canvas[-1][-1]], ["0", "9", "9", "4"])


def test_the_ends():
    check_close("mix(10, 20, 0)", mix(10, 20, 0), 10)
    check_close("mix(10, 20, 1)", mix(10, 20, 1), 20)


def test_between():
    check_close("mix(10, 20, 0.3)", mix(10, 20, 0.3), 13)
    check_close("mix(100, 500, 0.25)", mix(100, 500, 0.25), 200)


def test_backwards():
    check_close("mix(9, 4, 0.2)", mix(9, 4, 0.2), 8)
