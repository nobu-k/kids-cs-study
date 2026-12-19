def check(size: int, expected: int | None, expected_holes: list[tuple[int, int]]) -> None:
    holes = [(10, 5), (30, 20), (70, 8)]
    check_equal(f"allocate([(10, 5), (30, 20), (70, 8)], {size})", allocate(holes, size), expected)
    check_equal("the holes after that", holes, expected_holes)


def test_the_second_hole():
    check(12, 30, [(10, 5), (42, 8), (70, 8)])


def test_the_first_hole():
    check(3, 10, [(13, 2), (30, 20), (70, 8)])


def test_a_hole_is_used_up():
    check(5, 10, [(30, 20), (70, 8)])
    check(20, 30, [(10, 5), (70, 8)])


def test_no_hole_is_large_enough():
    check(21, None, [(10, 5), (30, 20), (70, 8)])
