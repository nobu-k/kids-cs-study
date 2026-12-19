def test_a_cube():
    corners = [(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]
    edges = [(a, b) for a in range(8) for b in range(a) if sum(p != q for p, q in zip(corners[a], corners[b])) == 1]
    for frame in range(36):
        canvas = new_canvas(49, 49)
        places: list[tuple[int, int]] = []
        for x, y, z in corners:
            x, z = rotate(x, z, math.pi * frame / 18)
            y, z = rotate(y, z, 0.5)
            x, y = project(x, y, z + 4, 48) or (0, 0)
            places.append((round(24 + x), round(24 + y)))
        for a, b in edges:
            draw_line(canvas, *places[a], *places[b], "c")
        show_picture("A cube in space", canvas)
    check_close("project(0, 0, 4, 48)", project(0, 0, 4, 48), (0, 0))


def test_twice_as_far():
    check_close("project(1, 2, 2, 10)", project(1, 2, 2, 10), (5, 10))
    check_close("project(1, 2, 4, 10)", project(1, 2, 4, 10), (2.5, 5))


def test_to_the_left():
    check_close("project(-3, 1, 1, 7)", project(-3, 1, 1, 7), (-21, 7))
