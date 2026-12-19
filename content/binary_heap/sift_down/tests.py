def check(items: list[int], position: int, expected: list[int]) -> None:
    h = heap_with(items)
    h._sift_down(position)
    check_equal(f"the items of {items} after _sift_down({position})", h._items, expected)


def test_sink_to_the_bottom():
    check([7, 3, 2, 8, 4, 5], 0, [2, 3, 5, 8, 4, 7])


def test_sink_to_the_left():
    check([9, 1, 2], 0, [1, 9, 2])


def test_sink_to_the_right():
    check([9, 2, 1], 0, [1, 2, 9])


def test_sink_when_there_is_only_a_left_child():
    check([9, 1], 0, [1, 9])
    check([5, 1, 2, 3], 0, [1, 3, 2, 5])


def test_stop_in_the_middle():
    check([4, 1, 2, 5, 6], 0, [1, 4, 2, 5, 6])


def test_stay_when_the_order_is_right():
    check([1, 3, 2, 7, 4], 0, [1, 3, 2, 7, 4])
    check([1], 0, [1])


def test_start_below_the_top():
    check([1, 9, 2, 7, 4], 1, [1, 4, 2, 7, 9])
