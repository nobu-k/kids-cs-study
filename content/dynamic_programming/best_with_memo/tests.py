def check(items: list[tuple[int, int]], capacity: int, expected: int) -> None:
    count = len(items)
    check_equal(
        f"best_with_memo({items}, {count}, {capacity}, {{}})", best_with_memo(items, count, capacity, {}), expected
    )


def test_three_items():
    check([(1, 2), (3, 5), (4, 6)], 5, 8)
    check([(1, 2), (3, 5), (4, 6)], 4, 7)


def test_no_items():
    check([], 2, 0)


def test_an_item_that_is_too_heavy():
    check([(4, 9)], 3, 0)


def test_each_item_exists_only_once():
    check([(1, 5)], 3, 5)


def test_several_light_items_beat_a_heavy_one():
    check([(5, 10), (2, 6), (3, 6)], 5, 12)


def test_only_the_first_items():
    items = [(1, 2), (3, 5), (4, 6)]
    check_equal(f"best_with_memo({items}, 1, 5, {{}})", best_with_memo(items, 1, 5, {}), 2)


def test_an_answer_that_is_known():
    items = [(1, 3), (2, 4), (2, 5)]
    memo = {(2, 4): 7, (2, 2): 4}
    check_equal(f"best_with_memo({items}, 3, 4, {memo})", best_with_memo(items, 3, 4, memo), 9)


def test_40_items():
    items = [(1 + i * 7 % 13, 1 + i * 11 % 17) for i in range(40)]
    check_finishes("items", [10, 13, 16, 18, 40], lambda count: best_with_memo(items, count, 100, {}), 230)
