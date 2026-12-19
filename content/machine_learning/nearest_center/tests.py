def check(centers: list[Point], point: Point, expected: int) -> None:
    check_equal(f"nearest_center({centers}, {point})", nearest_center(centers, point), expected)


def test_the_example():
    check([(2, 2), (8, 5)], (3, 1), 0)
    check([(2, 2), (8, 5)], (7, 7), 1)


def test_exactly_at_a_center():
    check([(2, 2), (8, 5), (4, 9)], (4, 9), 2)


def test_a_diagonal():
    check([(5, 0), (3, 3)], (0, 0), 1)
