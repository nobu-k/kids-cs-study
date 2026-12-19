def check(needs: list[int], rooms: list[int], expected: list[int | None]) -> None:
    check_equal(f"place_containers({needs}, {rooms})", place_containers(needs, rooms), expected)


def test_the_example():
    check([3, 4, 5, 4], [8, 8], [0, 0, 1, None])


def test_the_largest_ones_first():
    check([5, 4, 4, 3], [8, 8], [0, 1, 1, 0])


def test_a_small_one_still_fits():
    check([7, 7, 1], [7, 2], [0, None, 1])


def test_no_computers():
    check([1], [], [None])


def test_no_containers():
    check([], [8], [])
