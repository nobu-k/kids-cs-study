def check(cell_count: int, walls: list[tuple[int, int]], expected: list[tuple[int, int]]) -> None:
    check_equal(f"open_walls({cell_count}, {walls})", open_walls(cell_count, walls), expected)


def test_one_wall():
    check(2, [(0, 1)], [(0, 1)])


def test_four_cells():
    check(4, [(0, 1), (2, 3), (0, 2), (1, 3)], [(0, 1), (2, 3), (0, 2)])
    check(4, [(1, 3), (0, 2), (2, 3), (0, 1)], [(1, 3), (0, 2), (2, 3)])


def test_the_example():
    walls = [(0, 1), (2, 5), (1, 4), (4, 5), (1, 2), (3, 4), (0, 3)]
    check(6, walls, [(0, 1), (2, 5), (1, 4), (4, 5), (3, 4)])


def test_a_single_cell():
    check(1, [], [])


def test_a_large_maze():
    width = 20
    walls = [(cell, cell + 1) for cell in range(400) if cell % width != width - 1]
    walls += [(cell, cell + width) for cell in range(380)]
    walls.sort(key=lambda wall: (wall[0] * 37 + wall[1] * 101) % 211)
    opened = open_walls(400, walls)
    check_equal("the number of opened walls with 400 cells", len(opened), 399)
