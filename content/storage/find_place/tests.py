def check(slots: list[tuple[int, int]], length: int, page_size: int, expected: int | None) -> None:
    what = f"find_place({slots}, {length}, {page_size})"
    check_equal(what, find_place(slots, length, page_size), expected)


def test_the_first_row():
    check([], 20, 100, 80)


def test_the_next_row_goes_in_front():
    check([(80, 20), (70, 10)], 15, 100, 55)


def test_it_fits_exactly():
    check([(80, 20), (70, 10)], 58, 100, 12)


def test_no_room_for_the_slot():
    check([(80, 20), (70, 10)], 59, 100, None)
    check([(4, 96)], 1, 100, None)


def test_the_last_slot_is_not_the_lowest_row():
    check([(60, 10), (90, 10), (70, 20)], 10, 100, 50)
