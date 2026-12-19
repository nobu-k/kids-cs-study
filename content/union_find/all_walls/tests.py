def check(width: int, height: int, expected: list[tuple[int, int]]) -> None:
    check_equal(f"all_walls({width}, {height}), sorted", sorted(all_walls(width, height)), expected)


def test_the_example():
    check(3, 2, [(0, 1), (0, 3), (1, 2), (1, 4), (2, 5), (3, 4), (4, 5)])


def test_a_single_row():
    check(4, 1, [(0, 1), (1, 2), (2, 3)])


def test_a_single_column():
    check(1, 3, [(0, 1), (1, 2)])


def test_a_single_cell():
    check(1, 1, [])


def test_the_number_of_walls():
    check_equal("the number of walls with 10 x 7 cells", len(all_walls(10, 7)), 123)
