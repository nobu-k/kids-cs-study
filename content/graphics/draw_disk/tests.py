def check(width: int, height: int, cx: int, cy: int, radius: int, expected: list[str]) -> None:
    canvas = new_canvas(width, height)
    draw_disk(canvas, cx, cy, radius, "r")
    check_equal(f"draw_disk(canvas, {cx}, {cy}, {radius}, 'r')", rows_of(canvas), expected)


def test_a_face():
    canvas = new_canvas(41, 41)
    draw_disk(canvas, 20, 20, 19, "y")
    draw_disk(canvas, 20, 23, 11, "0")
    draw_disk(canvas, 20, 20, 11, "y")
    for x in (13, 27):
        draw_disk(canvas, x, 14, 3, "0")
        draw_disk(canvas, x + 1, 13, 1, "9")
    show_picture("A face made of disks", canvas)
    check_equal("the cell in the middle", canvas[20][20], "y")


def test_a_small_disk():
    check(5, 5, 2, 2, 2, ["..r..", ".rrr.", "rrrrr", ".rrr.", "..r.."])
    check(3, 3, 1, 1, 0, ["...", ".r.", "..."])


def test_beyond_the_edge():
    check(3, 3, 0, 0, 2, ["rrr", "rr.", "r.."])
    check(2, 2, -1, 0, 1, ["r.", ".."])
