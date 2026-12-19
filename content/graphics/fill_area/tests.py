def check(rows: list[str], x: int, y: int, expected: list[str]) -> None:
    canvas = [list(row) for row in rows]
    fill_area(canvas, x, y, "o")
    check_equal(f"fill_area({rows}, {x}, {y}, 'o')", rows_of(canvas), expected)


def test_a_window():
    canvas = new_canvas(41, 41)
    for cx, cy in ((14, 14), (26, 14), (14, 26), (26, 26)):
        ring = new_canvas(41, 41)
        draw_disk(ring, cx, cy, 13, "0")
        draw_disk(ring, cx, cy, 12, ".")
        for y in range(41):
            for x in range(41):
                canvas[y][x] = "0" if ring[y][x] == "0" else canvas[y][x]
    show_picture("Four rings", canvas)
    for x, y, color in ((20, 20, "y"), (6, 8, "r"), (34, 8, "g"), (6, 32, "b"), (34, 32, "p"), (20, 6, "c"), (20, 34, "o")):
        fill_area(canvas, x, y, color)
        show_picture("With some color", canvas)
    check_equal("the cell in the middle", canvas[20][20], "y")


def test_up_to_a_border():
    check(["..#..", "..#..", ".#...", "#...."], 0, 0, ["oo#..", "oo#..", "o#...", "#...."])


def test_the_border_itself():
    check(["..#..", "..#..", ".##.."], 2, 0, ["..o..", "..o..", ".oo.."])


def test_the_same_color():
    check(["o.", ".."], 0, 0, ["o.", ".."])
