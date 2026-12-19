def check(pages: list[int], room: int, expected: int) -> None:
    check_equal(f"count_loads({pages}, {room})", count_loads(pages, room), expected)


def test_a_table_is_read_twice():
    check([1, 2, 3, 4, 1, 2, 3, 4], 3, 6)


def test_enough_room():
    check([1, 2, 3, 1, 2, 3], 3, 3)


def test_three_times():
    check([1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5], 4, 9)


def test_room_for_one_page():
    check([1, 1, 2, 2, 1], 1, 3)


def test_no_pages():
    check([], 3, 0)
