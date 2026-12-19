def check(holes: list[tuple[int, int]], expected: list[tuple[int, int]]) -> None:
    check_equal(f"merge_holes({holes})", merge_holes(holes), expected)


def test_two_pairs():
    check([(10, 5), (15, 15), (40, 10), (50, 2)], [(10, 20), (40, 12)])


def test_three_in_a_row():
    check([(0, 5), (5, 5), (10, 5)], [(0, 15)])


def test_no_neighbors():
    check([(0, 5), (6, 5)], [(0, 5), (6, 5)])
    check([], [])
