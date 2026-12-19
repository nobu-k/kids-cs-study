def check(width: int, height: int, opened: list[tuple[int, int]], expected: list[str]) -> None:
    what = f"draw_maze({width}, {height}, {opened})"
    result = draw_maze(width, height, opened)
    check_equal(what + ", line by line", result, expected)


def test_the_example():
    check(
        3,
        2,
        [(0, 1), (1, 4), (3, 4), (2, 5), (4, 5)],
        [
            "#######",
            "#S  # #",
            "### # #",
            "#    G#",
            "#######",
        ],
    )


def test_two_cells():
    check(2, 1, [(0, 1)], ["#####", "#S G#", "#####"])


def test_a_single_column():
    check(1, 2, [(0, 1)], ["###", "#S#", "# #", "#G#", "###"])


def test_all_walls_are_closed():
    check(2, 2, [], ["#####", "#S# #", "#####", "# #G#", "#####"])
