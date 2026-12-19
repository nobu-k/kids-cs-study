def check(heap: list[int], expected: list[int]) -> None:
    what = f"{heap} after sift_down(heap, 0)"
    sift_down(heap, 0)
    check_equal(what, heap, expected)


def test_it_fits_already():
    check([1, 4, 2], [1, 4, 2])


def test_only_the_left_child_is_smaller():
    check([5, 3, 8], [3, 5, 8])


def test_only_the_right_child_is_smaller():
    check([5, 8, 3], [3, 8, 5])


def test_both_children_are_smaller():
    check([9, 4, 2, 7, 5], [2, 4, 9, 7, 5])


def test_several_levels():
    check([9, 2, 3, 6, 4, 8, 7], [2, 4, 3, 6, 9, 8, 7])
