def check(items: list[tuple[int, int]], capacity: int, expected: list[list[int]]) -> None:
    check_equal(f"best_values({items}, {capacity})", best_values(items, capacity), expected)


def test_the_example():
    check(
        [(1, 2), (3, 5), (4, 6)],
        5,
        [
            [0, 0, 0, 0, 0, 0],
            [0, 2, 2, 2, 2, 2],
            [0, 2, 2, 5, 7, 7],
            [0, 2, 2, 5, 7, 8],
        ],
    )


def test_no_items():
    check([], 2, [[0, 0, 0]])


def test_an_item_that_is_too_heavy():
    check([(4, 9)], 3, [[0, 0, 0, 0], [0, 0, 0, 0]])


def test_each_item_exists_only_once():
    check([(1, 5)], 3, [[0, 0, 0, 0], [0, 5, 5, 5]])


def test_several_light_items_beat_a_heavy_one():
    table = best_values([(5, 10), (2, 6), (3, 6)], 5)
    check_equal("the best value of (5, 10), (2, 6), (3, 6) with capacity 5", table[3][5], 12)


def test_forty_items():
    items = [(1 + i * 7 % 13, 1 + i * 11 % 17) for i in range(40)]
    table = best_values(items, 100)
    check_equal("the best value of 40 items with capacity 100", table[40][100], 230)
