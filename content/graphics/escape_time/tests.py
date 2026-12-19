def test_the_picture():
    for zoom in (1, 4, 16, 64):
        canvas = new_canvas(72, 48)
        for row in range(48):
            for column in range(72):
                x = -0.7435 + (column - 36) / 24 / zoom + (0.25 if zoom == 1 else 0)
                y = 0.1314 + (row - 24) / 24 / zoom - (0.1314 if zoom == 1 else 0)
                time = escape_time(x, y, 80) or 1
                canvas[row][column] = "0" if time == 80 else "234567899"[min(time // 4, 8)] if zoom == 1 else "bcgyormp"[time // 3 % 8]
        show_picture(f"Enlarged {zoom} times", canvas)
    check_equal("escape_time(0, 0, 80)", escape_time(0, 0, 80), 80)


def test_points_that_escape():
    check_equal("escape_time(2, 1, 50)", escape_time(2, 1, 50), 1)
    check_equal("escape_time(1, 0, 50)", escape_time(1, 0, 50), 3)
    check_equal("escape_time(0.5, 0, 50)", escape_time(0.5, 0, 50), 5)


def test_points_that_stay():
    check_equal("escape_time(-1, 0, 50)", escape_time(-1, 0, 50), 50)
    check_equal("escape_time(0, 1, 50)", escape_time(0, 1, 50), 50)
