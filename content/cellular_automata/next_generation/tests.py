def film(caption: str, grid: list[list[int]], steps: int) -> list[list[int]]:
    """Shows some generations, and returns the last one."""
    show_picture(caption, picture_of(grid))
    for _ in range(steps):
        grid = next_generation(grid) or [[0]]
        show_picture(caption, picture_of(grid))
    return grid


def test_a_glider():
    start = grid_of(".#..........", "..#.........", "###.........", *["............"] * 9)
    end = film("A glider", start, 48)
    check_equal("the grid after 48 steps, when the glider has returned", end, start)


def test_a_pulsar():
    half = ["..###...###..", ".............", "#....#.#....#", "#....#.#....#", "#....#.#....#", "..###...###.."]
    empty = "." * 13
    rows = [empty, empty, *half, empty, *reversed(half), empty, empty]
    start = grid_of(*[f"..{row}.." for row in rows])
    check_equal("the grid after 3 steps of a pulsar", film("A pulsar", start, 3), start)


def test_a_line_turns():
    result = next_generation(grid_of(".....", "..#..", "..#..", "..#..", "....."))
    check_equal("the next generation of three cells in a column", result, grid_of(".....", ".....", ".###.", ".....", "....."))
