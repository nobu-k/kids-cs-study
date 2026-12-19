def check(items: list[int], expected: bool) -> None:
    check_equal(f"_is_heap() for {items}", heap_with(items)._is_heap(), expected)


def test_a_heap():
    check([1, 3, 2, 7, 4, 9, 5, 8, 7], True)


def test_a_sorted_list_is_a_heap():
    check([1, 2, 3, 4, 5, 6], True)


def test_equal_elements_are_allowed():
    check([2, 2, 2, 2], True)


def test_a_wrong_left_child():
    check([3, 1, 4], False)
    check([1, 3, 2, 2, 4], False)


def test_a_wrong_right_child():
    check([3, 4, 1], False)
    check([1, 3, 2, 7, 2], False)


def test_tiny_heaps():
    check([], True)
    check([1], True)
