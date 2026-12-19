def check(pages: list[int], slots: int, expected: int) -> None:
    check_equal(f"count_misses({pages}, {slots})", count_misses(pages, slots), expected)


def test_two_pages_share_a_slot():
    check([5, 5, 9, 5], 4, 3)


def test_in_order():
    check([0, 0, 0, 1, 1, 1, 2, 2, 2], 4, 3)


def test_one_page_too_many():
    check([0, 1, 2, 3, 4, 0, 1, 2, 3, 4], 4, 7)


def test_jumping_around():
    check([0, 4, 8, 0, 4, 8], 4, 6)


def test_no_pages():
    check([], 4, 0)
