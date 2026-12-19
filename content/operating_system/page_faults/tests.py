def check(pages: list[int], room: int, expected: int) -> None:
    check_equal(f"page_faults({pages}, {room})", page_faults(pages, room), expected)


def test_the_example():
    check([1, 2, 1, 3, 4, 1], 3, 4)


def test_the_oldest_page_goes():
    check([1, 2, 3, 1, 4, 2], 3, 5)


def test_enough_room():
    check([1, 2, 3, 1, 2, 3, 1, 2, 3], 3, 3)


def test_one_page_too_many():
    # With a single page less, every access is a page fault.
    check([1, 2, 3, 1, 2, 3, 1, 2, 3], 2, 9)
