def check(order: list[int], capacity: int, expected: list[int]) -> None:
    check_equal(f"count_waits({order}, {capacity})", count_waits(order, capacity), expected)


def test_the_buffer_is_empty():
    check([1, 1, 0, 1], 3, [0, 2])


def test_the_buffer_is_full():
    check([0, 0, 0, 1, 0], 2, [1, 0])


def test_a_larger_buffer():
    order = [0, 0, 0, 0, 1, 1, 1, 1]
    check(order, 1, [3, 3])
    check(order, 2, [2, 2])
    check(order, 4, [0, 0])
