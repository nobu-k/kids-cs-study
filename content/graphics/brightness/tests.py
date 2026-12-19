def test_a_ball_in_the_light():
    size, center = 41, (0, 0, 5)
    for frame in range(18):
        lx, lz = rotate(0, -0.8, 2 * math.pi * frame / 18)
        canvas = new_canvas(size, size)
        for row in range(size):
            for column in range(size):
                x, y = (column - 20) / 40, (row - 20) / 40
                length = math.sqrt(x * x + y * y + 1)
                ray = (x / length, y / length, 1 / length)
                distance = hit_ball(ray, center, 2)
                if distance is not None:
                    nx, ny, nz = [(distance * d - c) / 2 for d, c in zip(ray, center)]
                    light = brightness((nx, ny, nz), (lx, -0.6, lz)) or 0
                    canvas[row][column] = str(min(round(1 + 8 * light), 9))
        show_picture("The lamp moves around the ball", canvas)
    check_close("brightness((0, 0, -1), (0, 0, -1))", brightness((0, 0, -1), (0, 0, -1)), 1)


def test_from_the_side():
    check_close("brightness((0, 0, -1), (1, 0, 0))", brightness((0, 0, -1), (1, 0, 0)), 0)


def test_slanted():
    check_close("brightness((0, 0, -1), (0.6, 0, -0.8))", brightness((0, 0, -1), (0.6, 0, -0.8)), 0.8)
    check_close("brightness((0.6, 0.8, 0), (0.8, 0.6, 0))", brightness((0.6, 0.8, 0), (0.8, 0.6, 0)), 0.96)


def test_from_behind():
    check_close("brightness((0, 0, -1), (0, 0, 1))", brightness((0, 0, -1), (0, 0, 1)), 0)
