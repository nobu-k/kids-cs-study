def test_two_balls():
    canvas = new_canvas(60, 44)
    for row in range(44):
        for column in range(60):
            x, y = (column - 29.5) / 40, (row - 21.5) / 40
            length = math.sqrt(x * x + y * y + 1)
            ray = (x / length, y / length, 1 / length)
            balls = [("r", (-1, 0, 5), 1.5), ("b", (1.5, 0.5, 7), 2)]
            hits = [(hit_ball(ray, center, radius), color) for color, center, radius in balls]
            hits = [hit for hit in hits if hit[0] is not None]
            canvas[row][column] = min(hits)[1] if hits else "."
    show_picture("The red ball is in front of the blue one", canvas)
    check_equal("the cell in the middle", canvas[22][30], "r")


def test_straight_ahead():
    check_close("hit_ball((0, 0, 1), (0, 0, 10), 2)", hit_ball((0, 0, 1), (0, 0, 10), 2), 8)


def test_touch_the_edge():
    check_close("hit_ball((0, 0, 1), (2, 0, 10), 2)", hit_ball((0, 0, 1), (2, 0, 10), 2), 10)


def test_miss():
    check_equal("hit_ball((0, 0, 1), (3, 0, 10), 2)", hit_ball((0, 0, 1), (3, 0, 10), 2), None)


def test_a_slanted_ray():
    check_close("hit_ball((0.6, 0, 0.8), (6, 0, 8), 1)", hit_ball((0.6, 0, 0.8), (6, 0, 8), 1), 9)
