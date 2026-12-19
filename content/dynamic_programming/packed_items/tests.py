def check(items: list[tuple[int, int]], capacity: int, expected: list[int]) -> None:
    table = best_values(items, capacity)
    check_equal(f"packed_items({items}, {capacity}, table)", packed_items(items, capacity, table), expected)


def test_the_example():
    check([(1, 2), (3, 5), (4, 6)], 5, [0, 2])


def test_everything_fits():
    check([(1, 2), (2, 3), (3, 4)], 10, [0, 1, 2])


def test_nothing_fits():
    check([(4, 9), (5, 9)], 3, [])


def test_the_last_item_is_not_needed():
    check([(2, 6), (3, 6), (5, 10)], 5, [0, 1])


def test_no_items():
    check([], 5, [])


def test_forty_items():
    items = [(1 + i * 7 % 13, 1 + i * 11 % 17) for i in range(40)]
    packed = packed_items(items, 100, best_values(items, 100))
    check_equal("the total value of the packed items", sum(items[i][1] for i in packed), 230)
    check_equal("they are not too heavy", sum(items[i][0] for i in packed) <= 100, True)
